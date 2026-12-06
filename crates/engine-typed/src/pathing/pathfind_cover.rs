//! The cover objects of `pathfind` (the `combatcoverlocation` area of `fallout shared/pathfinding`):
//! the covered-move request's cover point and cover pointer setters, the constructors and
//! destructors of `CombatCoverLocation`, `PathingCoverLocation`, `CoverReservationInfo` and
//! `CombatCoverSearchInfo` (with the scalar deleting destructor), and the random point near a
//! request's origin (`fn_006d33c0` with its `fn_006d34d0` random-path point).
//!
//! The one float chain of `fn_006d33c0` (a scale from the sine/cosine callees times the random
//! radius, stored as a float argument) follows the family's float rule: on the main thread the
//! `FMUL` is the x87 model's, else the plain `f64` product, rounded to a float either way.

use super::copy_point;

use super::layout::{
    CombatCoverLocation, CombatCoverSearchInfo, CoverReservationInfo, PathingCoverLocation,
    PathingLocation, PathingRequest, PathingRequestCoveredMove, SimpleArray,
};
use super::FAMILY;
use crate::native::{float_precision, to_float};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_mul;
use engine_core::{args, typed_call, Engine};

// Data.

/// The zero vector the game copies into fresh `NiPoint3`s.
const ZERO_VECTOR: u32 = 0x011f_426c;
/// The vtable `fn_006d3200` stores in a `PathingCoverLocation`.
const PATHING_COVER_LOCATION_VTABLE: u32 = 0x0106_cbc0;
/// `float` `FLT_MAX`: `fn_006d32e0` stores its negation as the time stamp.
const FLOAT_MAXIMUM: u32 = 0x0106_cb30;

// Callees (cdecl unless noted; `ECX` is the first word otherwise).

/// `cdecl (block)`: frees a block.
const MEMORY_FREE: u32 = 0x0040_1030;
/// `ECX` = location: `PathingLocation::~PathingLocation`.
const LOCATION_DESTRUCT: u32 = 0x004f_f7e0;
/// `ECX` = point: the `NiPoint3` constructor (does nothing).
const POINT3_DEFAULT_CONSTRUCTOR: u32 = 0x0068_15c0;
/// `ECX` = time stamp, stack (value): stores the value (`CombatTimeStamp` constructor).
const TIME_STAMP_CONSTRUCT: u32 = 0x0043_5de0;
/// `ECX` = array: constructs the `BSSimpleArray<PathingCoverLocation>`.
const COVER_LOCATION_ARRAY_CONSTRUCT: u32 = 0x006d_ae60;
/// No arguments, `float` in `ST0`: a random angle.
const RANDOM_ANGLE: u32 = 0x004a_4240;
/// `cdecl (min, max)`, `float` in `ST0`: a random number in the range.
const RANDOM_FLOAT: u32 = 0x0047_6b70;
/// `cdecl (angle)`, `float` in `ST0`: one of the two trigonometric functions of an angle in
/// radians; `004e44b0` and `004e44d0` apply the same one.
const ANGLE_SIN: u32 = 0x004e_44d0;
/// `cdecl (angle)`, `float` in `ST0`: the other one; `004e4470`, `004e4490` and `005b9e80`
/// apply it.
const ANGLE_COS: u32 = 0x004e_4490;
/// `ECX` = request: the address of its `Origin` location (+0x0C).
const REQUEST_ORIGIN: u32 = 0x0048_d150;
/// `ECX` = location, stack (out): copies the position (+4) to `out`, returns `out`.
const LOCATION_COPY_POSITION: u32 = 0x005c_3420;
/// `ECX` = cell, stack (position, out height): `TESObjectCELL::GetLandHeight` (Xbox PDB);
/// returns whether the cell has land.
const CELL_GET_LAND_HEIGHT: u32 = 0x0055_47c0;
/// `ECX` = location: `PathingLocation::ResolveToClosestNavmeshAndTriangle` (Xbox PDB), returns
/// whether it found one.
const LOCATION_RESOLVE_CLOSEST: u32 = 0x006d_dc00;
/// `ECX` = the holder (a `NiPointer` to a navmesh): the navmesh pointer it holds.
const NAV_HOLDER_GET: u32 = 0x0045_8b50;
/// `ECX` = the search `fn_006d34d0` runs: constructor.
const RANDOM_POINT_SEARCH_CONSTRUCT: u32 = 0x006a_8a80;
/// `ECX` = the same search: destructor.
const RANDOM_POINT_SEARCH_DESTRUCT: u32 = 0x006a_8b40;
/// `ECX` = the same search, stack (request, start, path nodes, goal nodes): builds the node
/// path.
const RANDOM_POINT_SEARCH_BUILD_NODE_PATH: u32 = 0x006a_8b60;
/// `ECX` = array: destructor of the second kind.
const NODE_ARRAY_B_DESTRUCT: u32 = 0x006a_bde0;

/// Copies `count` words from `source` to `destination`.
fn copy_words(e: &mut Engine, destination: u32, source: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(source + 4 * i);
        e.mem.set_u32(destination + 4 * i, word);
    }
}

/// Copies the five-word search node at `source` (a path node: navmesh pointer, triangle in the
/// low half of the second word, and three more words) to `destination`.
fn copy_search_node(e: &mut Engine, destination: u32, source: u32) {
    copy_words(e, destination, source, 5);
}

/// The last element of a node array (`array[count - 1]`).
fn last_node(e: &mut Engine, array: u32) -> u32 {
    let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array));
    typed_call!(
        FAMILY,
        0x006b_3160,
        super::search::entry_14(e, Ptr::<SimpleArray>::new(array), count.wrapping_sub(1))
    )
}

// Superseded at 006d30b0 by pathfind_cover::set_cover_location_point (kept for its callers).
/// Copies the point at `point` to the covered-move request's `CoverLocation` (+0xC8).
pub fn fn_006d30b0(e: &mut Engine, this: Ptr, point: Ptr) {
    copy_words(e, this.addr() + 0xc8, point.addr(), 3);
}

// Superseded at 006d30e0 by pathfind_cover::set_cover_search_info (kept for its callers).
/// Stores the covered-move request's `pCombatCoverSearchInfo` (+0x108).
pub fn fn_006d30e0(e: &mut Engine, this: Ptr<PathingRequestCoveredMove>, info: u32) {
    e.set(
        this,
        PathingRequestCoveredMove::combat_cover_search_info,
        Ptr::new(info),
    );
}

// Superseded at 006d3100 by pathfind_cover::set_cover_location (kept for its callers).
/// Stores the covered-move request's `pCombatCoverLocation` (+0x104).
pub fn fn_006d3100(e: &mut Engine, this: Ptr<PathingRequestCoveredMove>, location: u32) {
    e.set(
        this,
        PathingRequestCoveredMove::combat_cover_location,
        Ptr::new(location),
    );
}

// Superseded at 006d3120 by pathfind_cover::clear_cover (kept for its callers).
/// Clears the covered-move request's `pCombatCoverLocation` and `pCombatCoverSearchInfo`.
pub fn fn_006d3120(e: &mut Engine, this: Ptr<PathingRequestCoveredMove>) {
    e.set(
        this,
        PathingRequestCoveredMove::combat_cover_location,
        Ptr::NULL,
    );
    e.set(
        this,
        PathingRequestCoveredMove::combat_cover_search_info,
        Ptr::NULL,
    );
}

// Superseded at 006d3150 by pathfind_cover::combat_cover_location_new (kept for its callers).
/// Constructor of the 0x78-byte object `fn_006d2c80` stores in `pCombatCoverLocation` (the Xbox
/// PDB's `CombatCoverLocation`): clears its flags and location, copies the global zero vector
/// into `CoverSearchTargetLocation`, constructs the embedded `PathingCoverLocation` (+0x14),
/// clears the key and sets the time stamp to -1 and constructs the `CoverReservationInfo`
/// (+0x70). Returns `this`.
pub fn fn_006d3150(e: &mut Engine, this: Ptr<CombatCoverLocation>) -> Ptr<CombatCoverLocation> {
    e.set(this, CombatCoverLocation::dirty, 0u8);
    e.set(this, CombatCoverLocation::reserved, 0u8);
    e.set(this, CombatCoverLocation::cover_height, 0u8);
    e.set(this, CombatCoverLocation::location_key, 0);
    copy_words(e, this.addr() + 8, ZERO_VECTOR, 3);
    typed_call!(
        FAMILY,
        0x006d_3200,
        super::pathfind_cover_objects::cover_location_new(e, Ptr::new(this.addr() + 0x14))
    );
    e.set(this, CombatCoverLocation::cover_location_key, 0);
    e.set(this, CombatCoverLocation::last_moved_time_stamp, -1);
    typed_call!(
        FAMILY,
        0x006d_3280,
        cover_reservation_info_new(e, Ptr::new(this.addr() + 0x70))
    );
    this
}

// Superseded at 006d3200 by pathfind_cover_objects::cover_location_new (kept for its callers).
/// Constructor of the 0x54-byte `PathingCoverLocation`: the `PathingLocation` constructor, the
/// derived vtable (`0106cbc0`) and three default-constructed points at +0x28, +0x34 and +0x40.
/// Returns `this`.
pub fn fn_006d3200(e: &mut Engine, this: Ptr<PathingCoverLocation>) -> Ptr<PathingCoverLocation> {
    let _: Ptr<PathingLocation> =
        typed_call!(FAMILY, 0x006d_cbb0, super::location::new(e, this.cast()));
    e.mem.set_u32(this.addr(), PATHING_COVER_LOCATION_VTABLE);
    for offset in [0x28u32, 0x34, 0x40] {
        typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, this.addr() + offset)
        );
    }
    this
}

// Superseded at 006d3280 by pathfind_cover::cover_reservation_info_new (kept for its callers).
/// Constructor of the six-byte `CoverReservationInfo`: clears its six bytes. Returns `this`.
pub fn fn_006d3280(e: &mut Engine, this: Ptr<CoverReservationInfo>) -> Ptr<CoverReservationInfo> {
    for offset in 0..6 {
        e.mem.set_u8(this.addr() + offset, 0);
    }
    this
}

// Superseded at 006d32c0 by pathfind_cover_objects::cover_location_destruct (kept for its callers).
/// Destructor of `PathingCoverLocation`: destroys the `PathingLocation` base.
pub fn fn_006d32c0(e: &mut Engine, this: Ptr<PathingCoverLocation>) {
    e.call(LOCATION_DESTRUCT, &args![this]);
}

// Superseded at 006d32e0 by pathfind_cover_objects::combat_cover_search_info_new (kept for its callers).
/// Constructor of the 0x3C-byte object `fn_006d2c80` stores in `pCombatCoverSearchInfo` (the
/// Xbox PDB's `CombatCoverSearchInfo`): zero vector in `TargetLocation` and `Center`, radius 0,
/// the time stamp set to -`FLT_MAX` (`00435de0`), the cover location array constructed
/// (`006dae60`), the key, state and flag cleared. Returns `this`.
pub fn fn_006d32e0(e: &mut Engine, this: Ptr<CombatCoverSearchInfo>) -> Ptr<CombatCoverSearchInfo> {
    copy_words(e, this.addr(), ZERO_VECTOR, 3);
    copy_words(e, this.addr() + 0xc, ZERO_VECTOR, 3);
    e.set(this, CombatCoverSearchInfo::radius, 0.0f32);
    let maximum = e.global::<f32>(FLOAT_MAXIMUM);
    e.call(TIME_STAMP_CONSTRUCT, &args![this.addr() + 0x1c, -maximum]);
    e.call(COVER_LOCATION_ARRAY_CONSTRUCT, &args![this.addr() + 0x20]);
    e.set(this, CombatCoverSearchInfo::previous_cover_location_key, 0);
    e.set(this, CombatCoverSearchInfo::previous_cover_state, 0);
    e.set(this, CombatCoverSearchInfo::used_last_seen_location, 0u8);
    this
}

// Superseded at 006d3370 by pathfind_cover_objects::combat_cover_location_scalar_deleting_dtor (kept for its callers).
/// Scalar deleting destructor of `CombatCoverLocation`: runs `fn_006d33a0` and frees the block
/// when bit 0 of `flags` is set. Returns `this`.
pub fn fn_006d3370(
    e: &mut Engine,
    this: Ptr<CombatCoverLocation>,
    flags: u32,
) -> Ptr<CombatCoverLocation> {
    typed_call!(FAMILY, 0x006d_33a0, combat_cover_location_destruct(e, this));
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![this]);
    }
    this
}

// Superseded at 006d33a0 by pathfind_cover::combat_cover_location_destruct (kept for its callers).
/// Destructor of `CombatCoverLocation`: destroys the embedded `PathingCoverLocation` (+0x14).
pub fn fn_006d33a0(e: &mut Engine, this: Ptr<CombatCoverLocation>) {
    typed_call!(
        FAMILY,
        0x006d_32c0,
        super::pathfind_cover_objects::cover_location_destruct(e, Ptr::new(this.addr() + 0x14))
    );
}

// Superseded at 006d33c0 by pathfind_solvers_c::random_point_near_origin (kept for its callers).
/// Picks a random point near the request's origin and stores it in `out`. First tries
/// `fn_006d34d0` (a random point on the last triangle of a node path from the origin); if that
/// gives a point there is nothing more to do. Otherwise `out = origin position + (x, y, 0)`
/// with `(x, y)` a point on a circle of random radius between `fn_006d2c20` and `fn_006d2c40`
/// at a random angle, and `out.z` replaced by the origin cell's land height when the cell has
/// one.
pub fn fn_006d33c0(e: &mut Engine, request: Ptr<PathingRequest>, out: Ptr) {
    if typed_call!(FAMILY, 0x006d_34d0, fn_006d34d0(e, request, out)) {
        return;
    }
    let angle = e.call(RANDOM_ANGLE, &args![]).f32();
    let maximum = typed_call!(
        FAMILY,
        0x006d_2c40,
        super::pathfind_accessors::max_distance(e, request.cast())
    );
    let minimum = typed_call!(
        FAMILY,
        0x006d_2c20,
        super::pathfind_accessors::min_distance(e, request.cast())
    );
    let radius = e.call(RANDOM_FLOAT, &args![minimum, maximum]).f32();
    // `FMUL` of the callee's `ST0` (a float widened, so the product is exact in an `f64`)
    // times the radius, stored as a float argument: the x87 model's on the main thread, the
    // plain product else, rounded to a float either way.
    let y_scale = e.call(ANGLE_SIN, &args![angle]).f64();
    let y = if float_precision() {
        to_float(x87_mul(y_scale, f64::from(radius)))
    } else {
        to_float(y_scale * f64::from(radius))
    };
    let x_scale = e.call(ANGLE_COS, &args![angle]).f64();
    let x = if float_precision() {
        to_float(x87_mul(x_scale, f64::from(radius)))
    } else {
        to_float(x_scale * f64::from(radius))
    };
    e.with_stack(0x3c + 0x80, |e, block| {
        let ebp = block.addr() + 0x3c + 0x40;
        let at = |off: i32| ebp.wrapping_add(off as u32);
        let offset = at(-0x10);
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, offset, x, y, 0.0f32)
        );
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        let position = at(-0x28);
        let position = e
            .call(LOCATION_COPY_POSITION, &args![origin, position])
            .u32();
        let sum_result = at(-0x34);
        let sum = typed_call!(
            FAMILY,
            0x0043_9e90,
            super::point::add(
                e,
                Ptr::new(position),
                Ptr::new(sum_result),
                Ptr::new(offset)
            )
        )
        .addr();
        copy_words(e, out.addr(), sum, 3);
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        let cell = typed_call!(
            FAMILY,
            0x006d_d4f0,
            super::location::cell(e, Ptr::new(origin))
        );
        if cell == 0 {
            return;
        }
        let height = at(-0x18);
        if e.call(CELL_GET_LAND_HEIGHT, &args![cell, out.addr(), height])
            .bool()
        {
            let height = e.mem.f32(height);
            e.mem.set_f32(out.addr() + 8, height);
        }
    });
}

// Typed from 006d34d0
/// Finds a path from the request's origin with the random-point search (`006a8b60`) and stores
/// in `out` a random point (`006bbad0`) on the triangle at the end of the path. Fails when the
/// origin cannot be resolved, has no navmesh and triangle, or the search finds no path.
pub fn fn_006d34d0(e: &mut Engine, request: Ptr<PathingRequest>, out: Ptr) -> bool {
    e.with_stack(0x2134 + 0x80, |e, block| {
        let ebp = block.addr() + 0x2134 + 0x40;
        let at = |off: i32| ebp.wrapping_add(off as u32);
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        if !e.call(LOCATION_RESOLVE_CLOSEST, &args![origin]).bool() {
            return false;
        }
        let holder = at(-0x10);
        let triangle = at(-0x74);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb00,
            crate::extra_data::arrays::navmesh_ptr_null(e, holder)
        );
        e.mem.set_u16(triangle, 0xffff);
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        if !typed_call!(
            FAMILY,
            0x006d_d640,
            super::location::mesh_and_triangle(
                e,
                Ptr::new(origin),
                Ptr::new(holder),
                Ptr::new(triangle)
            )
        ) {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, holder)
            );
            return false;
        }
        let start = at(-0x4c);
        let navmesh = e.call(NAV_HOLDER_GET, &args![holder]).u32();
        e.mem.set_u32(start, navmesh);
        let start_triangle = e.mem.u16(triangle);
        e.mem.set_u16(start + 4, start_triangle);
        let search = at(-0x212c);
        e.call(RANDOM_POINT_SEARCH_CONSTRUCT, &args![search]);
        let path_nodes = at(-0x8c);
        typed_call!(
            FAMILY,
            0x006a_d1b0,
            super::navsearch::node_scrap_array_new(e, Ptr::new(path_nodes), 0x20, 0, 0)
        );
        let goal_nodes = at(-0x38);
        typed_call!(
            FAMILY,
            0x006a_d250,
            super::navsearch::link_scrap_array_new(e, Ptr::new(goal_nodes), 0x20, 0, 0)
        );
        let built = e
            .call(
                RANDOM_POINT_SEARCH_BUILD_NODE_PATH,
                &args![search, request, start, path_nodes, goal_nodes],
            )
            .bool();
        if !built {
            e.call(NODE_ARRAY_B_DESTRUCT, &args![goal_nodes]);
            typed_call!(
                FAMILY,
                0x006a_bc50,
                super::max_cost::scrap_array_dtor(e, Ptr::new(path_nodes))
            );
            e.call(RANDOM_POINT_SEARCH_DESTRUCT, &args![search]);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, holder)
            );
            return false;
        }
        let last = at(-0x24);
        let element = last_node(e, path_nodes);
        copy_search_node(e, last, element);
        // Three corner points, constructed by the vector constructor iterator, then read
        // from the triangle's vertices.
        let corners = at(-0x70);
        e.call(
            0x0040_1050,
            &args![corners, 0xcu32, 3u32, POINT3_DEFAULT_CONSTRUCTOR],
        );
        let last_navmesh = e.mem.u32(last);
        let last_triangle = e.mem.u16(last + 4);
        let record = typed_call!(
            FAMILY,
            0x0055_82f0,
            super::navmesh::triangle(e, Ptr::new(last_navmesh), last_triangle)
        )
        .addr();
        for corner in 0..3u32 {
            let vertex_index = typed_call!(
                FAMILY,
                0x0055_82d0,
                super::navmesh::vertex(e, Ptr::new(record), corner)
            );
            let vertex = typed_call!(
                FAMILY,
                0x0068_f0a0,
                super::navmesh::vertex_point(e, Ptr::new(last_navmesh), vertex_index)
            )
            .addr();
            copy_words(e, corners + 12 * corner, vertex, 3);
        }
        let point_result = at(-0x213c);
        let point = typed_call!(
            FAMILY,
            0x006b_bad0,
            super::circle::random_in_triangle(
                e,
                Ptr::new(point_result),
                Ptr::new(corners),
                Ptr::new(corners + 12),
                Ptr::new(corners + 24)
            )
        )
        .addr();
        copy_words(e, out.addr(), point, 3);
        e.call(NODE_ARRAY_B_DESTRUCT, &args![goal_nodes]);
        typed_call!(
            FAMILY,
            0x006a_bc50,
            super::max_cost::scrap_array_dtor(e, Ptr::new(path_nodes))
        );
        e.call(RANDOM_POINT_SEARCH_DESTRUCT, &args![search]);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fa40,
            crate::extra_data::arrays::navmesh_ptr_drop(e, holder)
        );
        true
    })
}

/// `006d3200`: the `PathingCoverLocation` constructor.
const COVER_LOCATION_CONSTRUCT: u32 = 0x006d_3200;

/// `006d32c0`: the `PathingCoverLocation` destructor.
const COVER_LOCATION_DESTRUCT: u32 = 0x006d_32c0;

// Typed from 006d30b0
/// Copies the point at `point` to the covered-move request's `CoverLocation` (+0xC8).
pub fn set_cover_location_point(e: &mut Engine, this: Ptr, point: Ptr) {
    copy_point(
        e,
        Ptr::new(point.addr()),
        this.cast::<PathingRequestCoveredMove>()
            .at(PathingRequestCoveredMove::cover_location),
    );
}

// Typed from 006d30e0
/// Stores the covered-move request's `pCombatCoverSearchInfo` (+0x108).
pub fn set_cover_search_info(e: &mut Engine, this: Ptr<PathingRequestCoveredMove>, info: u32) {
    e.set(
        this,
        PathingRequestCoveredMove::combat_cover_search_info,
        Ptr::new(info),
    );
}

// Typed from 006d3100
/// Stores the covered-move request's `pCombatCoverLocation` (+0x104).
pub fn set_cover_location(e: &mut Engine, this: Ptr<PathingRequestCoveredMove>, location: u32) {
    e.set(
        this,
        PathingRequestCoveredMove::combat_cover_location,
        Ptr::new(location),
    );
}

// Typed from 006d3120
/// Clears the covered-move request's `pCombatCoverLocation` and `pCombatCoverSearchInfo`.
pub fn clear_cover(e: &mut Engine, this: Ptr<PathingRequestCoveredMove>) {
    e.set(
        this,
        PathingRequestCoveredMove::combat_cover_location,
        Ptr::new(0),
    );
    e.set(
        this,
        PathingRequestCoveredMove::combat_cover_search_info,
        Ptr::new(0),
    );
}

// Typed from 006d3150
/// `CombatCoverLocation` constructor: clears its flags and location, copies the zero vector into
/// `CoverSearchTargetLocation`, constructs the embedded `PathingCoverLocation` (+0x14), clears
/// the key and sets the time stamp to -1, and constructs the `CoverReservationInfo` (+0x70).
/// Returns `this`.
pub fn combat_cover_location_new(
    e: &mut Engine,
    this: Ptr<CombatCoverLocation>,
) -> Ptr<CombatCoverLocation> {
    e.set(this, CombatCoverLocation::dirty, 0);
    e.set(this, CombatCoverLocation::reserved, 0);
    e.set(this, CombatCoverLocation::cover_height, 0);
    e.set(this, CombatCoverLocation::location_key, 0);
    copy_point(
        e,
        Ptr::new(ZERO_VECTOR),
        this.at(CombatCoverLocation::search_target),
    );
    e.call(COVER_LOCATION_CONSTRUCT, &args![this.byte_add(0x14)]);
    e.set(this, CombatCoverLocation::cover_location_key, 0);
    e.set(this, CombatCoverLocation::last_moved_time_stamp, -1);
    typed_call!(
        FAMILY,
        0x006d_3280,
        cover_reservation_info_new(e, this.at(CombatCoverLocation::reservation_info))
    );
    this
}

// Typed from 006d3280
/// `CoverReservationInfo` constructor: clears its six bytes. Returns `this`.
pub fn cover_reservation_info_new(
    e: &mut Engine,
    this: Ptr<CoverReservationInfo>,
) -> Ptr<CoverReservationInfo> {
    for offset in 0..6 {
        e.mem.set_u8(this.addr() + offset, 0);
    }
    this
}

// Typed from 006d33a0
/// `CombatCoverLocation` destructor: destroys the embedded `PathingCoverLocation` (+0x14).
pub fn combat_cover_location_destruct(e: &mut Engine, this: Ptr<CombatCoverLocation>) {
    e.call(COVER_LOCATION_DESTRUCT, &args![this.byte_add(0x14)]);
}

// Typed from 006d6ee0
/// Stores the three points of a `PathingCoverLocation` (the left vertex at +0x28, the right
/// vertex at +0x34 and the edge direction at +0x40) from the three points given.
pub fn set_cover_points(
    e: &mut Engine,
    this: Ptr<PathingCoverLocation>,
    left: Ptr,
    right: Ptr,
    direction: Ptr,
) {
    copy_point(
        e,
        Ptr::new(left.addr()),
        this.at(PathingCoverLocation::point_28),
    );
    copy_point(
        e,
        Ptr::new(right.addr()),
        this.at(PathingCoverLocation::point_34),
    );
    copy_point(
        e,
        Ptr::new(direction.addr()),
        this.at(PathingCoverLocation::point_40),
    );
}
