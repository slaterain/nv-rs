//! `PathingSearchRayCast` (the `pathingsearchraycast` unit of `fallout shared/pathfinding`): the
//! straight-path search for a `RayCastPathRequest` with Havok ray casts. The constructor and the
//! two destructors, `BuildPath` (the no-mesh case with its bounds square and the under-water
//! single cast, and the goal/start cases casting between the goal and the first edge), the ray
//! cast cache's build and release over the bounds' AABB, `InitRayCasts` (the filter, cache, pick
//! data and collector), the stepped cast (in steps of the actor radius) and the single cast
//! through the Havok world's virtual +0xC8, the bounds over the edges' points and the goal, and
//! the edge removal from the request's `Edges` array.
//!
//! Native float maths (ADR-0014's float rule, [`super`]'s floats): the one quotient in the stepped
//! cast (length over the actor radius) runs at the running thread's precision ([`Real`]), as the
//! exe's `FDIV` does; the height difference at the last cast is one subtraction stored to a float
//! the same way. Floats the exe only moves through the x87 stack are copied as words.

use super::layout::{
    NavMesh, NavMeshInfo, PathingLocation, PathingLocationImage, SimpleArray, SimpleArrayImage,
};
use super::{copy_point, double_global, float, float_global, low_word, real, FAMILY};
use crate::culling::layout::{NiPoint3, NiPoint3Image};
use crate::image;
use crate::native::{float_precision, to_float, Real};
use engine_core::ptr::{Inline, Ptr};
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

image! {
    /// `PathingSearchRayCast` (Xbox PDB), 0x94 bytes: both locations, the request, the type, the
    /// bounds, the actor radius, the Havok cache, world, pick data and collector, the cast count,
    /// and the drop and step limits.
    pub struct PathingSearchRayCast / PathingSearchRayCastImage: 0x94 {
        0x00 vtable: u32,
        0x04 start_location: Inline<PathingLocation> = PathingLocationImage,
        0x2c goal_location: Inline<PathingLocation> = PathingLocationImage,
        0x54 request: Ptr,
        0x58 e_type: u32,
        0x5c bounds_min: Inline<NiPoint3> = NiPoint3Image,
        0x68 bounds_max: Inline<NiPoint3> = NiPoint3Image,
        0x74 actor_radius: f32,
        0x78 cache: Ptr,
        0x7c havok_world: Ptr,
        0x80 pick_data: Ptr,
        0x84 collector: Ptr,
        0x88 ray_cast_count: i32,
        0x8c max_drop: f32,
        0x90 max_step: f32,
    }

    /// `RayCastPathRequest` (Xbox PDB), 0x68 bytes: the type, the initial pathing request, both
    /// locations and the `Edges` array (0x18-byte elements, the point at +0x0C).
    pub struct RayCastPathRequest / RayCastPathRequestImage: 0x68 {
        0x00 e_type: u32,
        0x04 initial_request: Ptr,
        0x08 start_location: Inline<PathingLocation> = PathingLocationImage,
        0x30 goal_location: Inline<PathingLocation> = PathingLocationImage,
        0x58 edges: Inline<SimpleArray> = SimpleArrayImage,
    }

    /// `RayCastPath` (Xbox PDB), 0x18 bytes: the type, the result and the `Nodes` array.
    pub struct RayCastPath / RayCastPathImage: 0x18 {
        0x00 e_type: u32,
        0x04 result: u32,
        0x08 nodes: Inline<SimpleArray> = SimpleArrayImage,
    }
}

/// `RCRT_START` (`RAYCAST_REQUEST_TYPE`).
const RCRT_START: u32 = 0;
/// `RCRT_GOAL`.
const RCRT_GOAL: u32 = 1;
/// `RCRT_NOMESH`.
const RCRT_NOMESH: u32 = 2;
/// `RCP_NONE` (`RAYCASTPATH_RESULT`).
const RCP_NONE: u32 = 0;
/// `RCP_SUCCESS`.
const RCP_SUCCESS: u32 = 1;
/// `RCP_FAILED`.
const RCP_FAILED: u32 = 2;

/// `PathingSearchRayCast`'s vtable (slot 0 is `006e6280`).
const VTABLE: u32 = 0x0106_d47c;
/// The `Setting` whose value becomes `max_drop` (`011cff94`).
const MAX_DROP_SETTING: u32 = 0x011c_ff94;
/// `32.0` (`float`, `0101e340`): `max_step`, and the smallest actor radius.
const MAX_STEP: u32 = 0x0101_e340;
/// `0.5` (`float`, `01016248`).
const HALF_FLOAT: u32 = 0x0101_6248;
/// `0.5` (`double`, `01011588`).
const HALF_DOUBLE: u32 = 0x0101_1588;
/// `0.1` (`float`, `0101e2bc`): how far an edge point is moved toward its triangle's center.
const TENTH: u32 = 0x0101_e2bc;
/// `64.0` (`double`, `010240c0`): the largest height difference the last cast of
/// [`stepped_cast`] accepts.
const MAX_HEIGHT_DIFFERENCE: u32 = 0x0102_40c0;
/// `FLT_MAX` (`01016970`) and `-FLT_MAX` (`01015f5c`): the bounds' start.
const LARGEST: u32 = 0x0101_6970;
const LOWEST: u32 = 0x0101_5f5c;
/// Size of a `NavMeshEdgeLocation` (an `Edges` element).
const EDGE_SIZE: u32 = 0x18;
/// Offset of a `NavMeshEdgeLocation`'s `Location` point.
const EDGE_LOCATION: u32 = 0x0c;
/// Bytes of `build_path`'s frame below `EBP`.
const BUILD_PATH_FRAME: u32 = 0x1b0;
/// Bytes of `stepped_cast`'s frame below `EBP`.
const STEP_FRAME: u32 = 0x6c;

/// Callees by address (none of them is native).
const LOCATION_DESTROY: u32 = 0x004f_f7e0;
const SETTING_VALUE: u32 = 0x0040_3e20;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const LOCATION_POSITION: u32 = 0x005c_3420;
const UNITIZE: u32 = 0x0045_7910;
const REQUEST_ORIGIN: u32 = 0x0048_d150;
const WATER_HEIGHT: u32 = 0x0054_71e0;
const CELL_HAVOK_WORLD: u32 = 0x0045_43c0;
const NODES_ADD: u32 = 0x006c_f1b0;
const NODES_LAST: u32 = 0x006c_edd0;
const IS_EMPTY: u32 = 0x0076_b610;
const FIRST_EDGE: u32 = 0x006c_edf0;
const EDGE_AT: u32 = 0x006c_ee10;
const EDGE_COPY: u32 = 0x006c_b900;
const RAY_CAST_STEP: u32 = 0x006e_6f90;
const FILTER_MARK_26: u32 = 0x004a_39f0;
const FILTER_MARK_3: u32 = 0x0059_ce80;
const ALIGNED_ALLOCATE: u32 = 0x0055_3320;
const ALIGNED_FREE: u32 = 0x0055_3380;
const PLACEMENT: u32 = 0x006e_6da0;
const PICK_DATA_CONSTRUCT: u32 = 0x004a_3c20;
const PICK_DATA_SET_FILTER: u32 = 0x004a_3f70;
const COLLECTOR_CONSTRUCT: u32 = 0x0062_a220;
const PICK_DATA_GIVE_COLLECTOR: u32 = 0x0059_ceb0;
const AABB_CONSTRUCT: u32 = 0x0043_7c10;
const WORLD_LOCK: u32 = 0x0055_33c0;
const WORLD_INNER: u32 = 0x0054_1c80;
const WORD_AT_58: u32 = 0x0062_86d0;
const CACHE_FREE: u32 = 0x005e_0b60;
const PICK_RESULT_RESET: u32 = 0x0062_a2b0;
const COLLECTOR_RESET: u32 = 0x0062_a290;
const PICK_DATA_SET_FROM: u32 = 0x004a_3da0;
const PICK_DATA_SET_TO: u32 = 0x004a_3eb0;
const SHRUNK_CAPACITY: u32 = 0x0086_9600;
const EDGES_DESTROY: u32 = 0x0072_ba80;

/// The local at `EBP - off` of a frame block of `size` bytes.
fn local(frame: Ptr, size: u32, off: u32) -> u32 {
    frame.addr() + size - off
}

/// `005c3420` (thiscall `(location, result)`, `RET 4`): copies the location's point (+4) into
/// `result` and returns it.
fn position(e: &mut Engine, location: u32, result: u32) -> u32 {
    e.call(LOCATION_POSITION, &args![location, result]).u32()
}

/// `BuildPath`'s `RCRT_NOMESH` case: copies start and goal, sets the bounds to a square of the
/// larger horizontal extent around the midpoint between the lower and the higher end; without
/// ray casts the result is `RCP_FAILED`. When both ends are in cells and below their water
/// height one cast ([`single_cast`]) decides, else the stepped casts ([`stepped_cast`]) between
/// the request's start and goal; on success both become the path's nodes (`RCP_SUCCESS`), else
/// `RCP_FAILED`.
fn build_no_mesh_path(
    e: &mut Engine,
    this: Ptr<PathingSearchRayCast>,
    request: Ptr<RayCastPathRequest>,
    path: Ptr<RayCastPath>,
    frame: Ptr,
) -> u32 {
    let l = |off: u32| local(frame, BUILD_PATH_FRAME, off);
    let start = this.at(PathingSearchRayCast::start_location);
    let goal = this.at(PathingSearchRayCast::goal_location);
    typed_call!(
        FAMILY,
        0x006d_cce0,
        super::location::assign(e, goal, request.at(RayCastPathRequest::goal_location))
    );
    typed_call!(
        FAMILY,
        0x006d_cce0,
        super::location::assign(e, start, request.at(RayCastPathRequest::start_location))
    );

    // The larger horizontal extent of goal - start.
    let from = position(e, start.addr(), l(0xa8));
    let to = position(e, goal.addr(), l(0x9c));
    typed_call!(
        FAMILY,
        0x0043_9ef0,
        super::point::subtract(
            e,
            Ptr::<NiPoint3>::new(to),
            Ptr::<NiPoint3>::new(l(0x30)),
            Ptr::<NiPoint3>::new(from)
        )
    );
    let dy = f32::from_bits(e.mem.u32(l(0x30) + 4));
    let abs_y = typed_call!(FAMILY, 0x0040_8840, super::point::abs(e, dy));
    let dx = f32::from_bits(e.mem.u32(l(0x30)));
    let abs_x = typed_call!(FAMILY, 0x0040_8840, super::point::abs(e, dx));
    let extent = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, abs_x, abs_y)
    );
    e.mem.set_f32(l(0x24), extent);

    // The lower and the higher of the two heights.
    let to = position(e, goal.addr(), l(0xb4));
    let from = position(e, start.addr(), l(0xc0));
    let start_z = f32::from_bits(e.mem.u32(from + 8));
    let goal_z = f32::from_bits(e.mem.u32(to + 8));
    let low = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_ebd0,
        crate::draw_f::helpers::float_min(e, start_z, goal_z)
    );
    e.mem.set_f32(l(0x1c), low);
    let to = position(e, goal.addr(), l(0xcc));
    let from = position(e, start.addr(), l(0xd8));
    let start_z = f32::from_bits(e.mem.u32(from + 8));
    let goal_z = f32::from_bits(e.mem.u32(to + 8));
    let high = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, start_z, goal_z)
    );
    e.mem.set_f32(l(0x20), high);

    // The midpoint, and the bounds: a square of the extent around it.
    let half = float_global(e, HALF_FLOAT);
    let from = position(e, start.addr(), l(0xf0));
    let to = position(e, goal.addr(), l(0xe4));
    typed_call!(
        FAMILY,
        0x0043_9e90,
        super::point::add(
            e,
            Ptr::<NiPoint3>::new(to),
            Ptr::<NiPoint3>::new(l(0xfc)),
            Ptr::<NiPoint3>::new(from)
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_bb20,
        crate::dispatch::math::times(
            e,
            Ptr::<NiPoint3>::new(l(0xfc)),
            Ptr::<NiPoint3>::new(l(0x18)),
            half
        )
    );
    let half_double = double_global(e, HALF_DOUBLE);
    let extent = e.mem.f32(l(0x24));
    let half_extent = to_float(f64::from(extent) * half_double);
    let offset = typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, l(0x108), half_extent, half_extent, 0.0)
    );
    typed_call!(
        FAMILY,
        0x0043_9ef0,
        super::point::subtract(
            e,
            Ptr::<NiPoint3>::new(l(0x18)),
            Ptr::<NiPoint3>::new(l(0x114)),
            Ptr::new(offset)
        )
    );
    copy_point(
        e,
        Ptr::<NiPoint3>::new(l(0x114)),
        this.at(PathingSearchRayCast::bounds_min),
    );
    let offset = typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, l(0x120), half_extent, half_extent, 0.0)
    );
    typed_call!(
        FAMILY,
        0x0043_9e90,
        super::point::add(
            e,
            Ptr::<NiPoint3>::new(l(0x18)),
            Ptr::<NiPoint3>::new(l(0x12c)),
            Ptr::new(offset)
        )
    );
    copy_point(
        e,
        Ptr::<NiPoint3>::new(l(0x12c)),
        this.at(PathingSearchRayCast::bounds_max),
    );
    e.set(
        this.at(PathingSearchRayCast::bounds_min),
        NiPoint3::z,
        f32::from_bits(e.mem.u32(l(0x1c))),
    );
    e.set(
        this.at(PathingSearchRayCast::bounds_max),
        NiPoint3::z,
        f32::from_bits(e.mem.u32(l(0x20))),
    );

    if !typed_call!(FAMILY, 0x006e_6c00, init_ray_casts(e, this)) {
        e.set(path, RayCastPath::result, RCP_FAILED);
        return RCP_FAILED;
    }

    // Both ends under water: one cast between them.
    let mut under_water = false;
    if typed_call!(FAMILY, 0x006d_d4f0, super::location::cell(e, start)) != 0
        && typed_call!(FAMILY, 0x006d_d4f0, super::location::cell(e, goal)) != 0
    {
        let from = position(e, start.addr(), l(0x138));
        let cell = typed_call!(FAMILY, 0x006d_d4f0, super::location::cell(e, start));
        let water = e.call(WATER_HEIGHT, &args![cell]).f64();
        if f64::from(e.mem.f32(from + 8)) < water {
            let to = position(e, goal.addr(), l(0x144));
            let cell = typed_call!(FAMILY, 0x006d_d4f0, super::location::cell(e, goal));
            let water = e.call(WATER_HEIGHT, &args![cell]).f64();
            under_water = f64::from(e.mem.f32(to + 8)) < water;
        }
    }
    let found = if under_water {
        let to = position(e, goal.addr(), l(0x150));
        let from = position(e, start.addr(), l(0x15c));
        typed_call!(
            FAMILY,
            0x006e_7190,
            single_cast(e, this, Ptr::new(from), Ptr::new(to))
        )
    } else {
        let to = position(
            e,
            request.at(RayCastPathRequest::goal_location).addr(),
            l(0x168),
        );
        let from = position(
            e,
            request.at(RayCastPathRequest::start_location).addr(),
            l(0x174),
        );
        typed_call!(
            FAMILY,
            0x006e_6e40,
            stepped_cast(e, this, Ptr::new(from), Ptr::new(to))
        )
    };
    record_no_mesh_result(e, request, path, found);
    typed_call!(FAMILY, 0x006e_6db0, release_ray_casts(e, this));
    e.get(path, RayCastPath::result)
}

/// Records the outcome of a no-mesh cast: on success the request's start and goal become the
/// path's nodes.
fn record_no_mesh_result(
    e: &mut Engine,
    request: Ptr<RayCastPathRequest>,
    path: Ptr<RayCastPath>,
    found: bool,
) {
    if found {
        let nodes = path.at(RayCastPath::nodes);
        e.call(
            NODES_ADD,
            &args![nodes, request.at(RayCastPathRequest::start_location)],
        );
        e.call(
            NODES_ADD,
            &args![nodes, request.at(RayCastPathRequest::goal_location)],
        );
        e.set(path, RayCastPath::result, RCP_SUCCESS);
    } else {
        e.set(path, RayCastPath::result, RCP_FAILED);
    }
}

/// `BuildPath`'s success case for an edge: the point of the first edge, moved a tenth of the way
/// toward its triangle's center, becomes the second node after the goal.
fn add_edge_nodes(
    e: &mut Engine,
    this: Ptr<PathingSearchRayCast>,
    edges: u32,
    path: Ptr<RayCastPath>,
    frame: Ptr,
) {
    let l = |off: u32| local(frame, BUILD_PATH_FRAME, off);
    let first = e.call(FIRST_EDGE, &args![edges]).u32();
    e.call(EDGE_COPY, &args![l(0x50), first]);
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_fb00,
        crate::extra_data::arrays::navmesh_ptr_null(e, l(0x38))
    );
    let info = e.mem.u32(l(0x50));
    if !typed_call!(
        FAMILY,
        0x0069_ad00,
        super::navmesh::resolve(e, Ptr::<NavMeshInfo>::new(info), Ptr::new(l(0x38)))
    ) {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0084_54f0,
            crate::dispatch::refs::array_clear(e, Ptr::new(edges), 1)
        );
        e.set(path, RayCastPath::result, RCP_FAILED);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fa40,
            crate::extra_data::arrays::navmesh_ptr_drop(e, l(0x38))
        );
        return;
    }
    copy_point(
        e,
        Ptr::<NiPoint3>::new(l(0x50) + EDGE_LOCATION),
        Ptr::<NiPoint3>::new(l(0x68)),
    );
    let triangle = e.mem.u16(l(0x4c));
    let mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, l(0x38)));
    typed_call!(
        FAMILY,
        0x0055_8220,
        super::navmesh::center(
            e,
            Ptr::<NavMesh>::new(mesh),
            Ptr::<NiPoint3>::new(l(0x5c)),
            triangle
        )
    );
    let tenth = float_global(e, TENTH);
    typed_call!(
        FAMILY,
        0x0043_9ef0,
        super::point::subtract(
            e,
            Ptr::<NiPoint3>::new(l(0x5c)),
            Ptr::<NiPoint3>::new(l(0x198)),
            Ptr::<NiPoint3>::new(l(0x68))
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_bb20,
        crate::dispatch::math::times(
            e,
            Ptr::<NiPoint3>::new(l(0x198)),
            Ptr::<NiPoint3>::new(l(0x1a4)),
            tenth
        )
    );
    typed_call!(
        FAMILY,
        0x0063_c8a0,
        super::point::add_to(
            e,
            Ptr::<NiPoint3>::new(l(0x68)),
            Ptr::<NiPoint3>::new(l(0x1a4))
        )
    );
    let triangle = e.mem.u16(l(0x4c));
    let info = e.mem.u32(l(0x50));
    e.call(
        0x006d_d010,
        &args![
            Ptr::<PathingLocation>::new(l(0x90)),
            l(0x68),
            info,
            triangle
        ],
    );
    let nodes = path.at(RayCastPath::nodes);
    e.call(
        NODES_ADD,
        &args![nodes, this.at(PathingSearchRayCast::goal_location)],
    );
    e.call(NODES_ADD, &args![nodes, l(0x90)]);
    let last = e.call(NODES_LAST, &args![nodes]).u32();
    e.call(0x006d_d6f0, &args![Ptr::<PathingLocation>::new(last), 0]);
    e.set(path, RayCastPath::result, RCP_SUCCESS);
    e.call(LOCATION_DESTROY, &args![l(0x90)]);
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_fa40,
        crate::extra_data::arrays::navmesh_ptr_drop(e, l(0x38))
    );
}

/// `BoundsMin` or `BoundsMax` component `at` combined with the component at `value_at` through
/// `float_min`/`float_max`: `combine(value, current)`.
fn combine_bound(e: &mut Engine, max: bool, at: u32, value_at: impl FnOnce(&mut Engine) -> u32) {
    let current = f32::from_bits(e.mem.u32(at));
    let value_at = value_at(e);
    let value = f32::from_bits(e.mem.u32(value_at));
    let result = if max {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_4010,
            crate::draw_f::helpers::float_max(e, value, current)
        )
    } else {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_ebd0,
            crate::draw_f::helpers::float_min(e, value, current)
        )
    };
    e.mem.set_f32(at, result);
}

// Typed from 006e61a0
/// `PathingSearchRayCast::PathingSearchRayCast` (Xbox PDB): stores the vtable, constructs both
/// locations and bounds, clears the Havok pointers and the cast count (`cache` is left as it is),
/// takes `max_drop` from the `Setting` at `011cff94` and `max_step` = 32.0. Returns `this`.
pub fn construct(e: &mut Engine, this: Ptr<PathingSearchRayCast>) -> Ptr<PathingSearchRayCast> {
    e.mem.set_u32(this.addr(), VTABLE);
    typed_call!(
        FAMILY,
        0x006d_cbb0,
        super::location::new(e, this.at(PathingSearchRayCast::start_location))
    );
    typed_call!(
        FAMILY,
        0x006d_cbb0,
        super::location::new(e, this.at(PathingSearchRayCast::goal_location))
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.at(PathingSearchRayCast::bounds_min))
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.at(PathingSearchRayCast::bounds_max))
    );
    e.set(this, PathingSearchRayCast::havok_world, Ptr::NULL);
    e.set(this, PathingSearchRayCast::collector, Ptr::NULL);
    e.set(this, PathingSearchRayCast::pick_data, Ptr::NULL);
    e.set(this, PathingSearchRayCast::ray_cast_count, 0);
    let value = e.call(SETTING_VALUE, &args![MAX_DROP_SETTING]).u32();
    e.set(
        this,
        PathingSearchRayCast::max_drop,
        f32::from_bits(e.mem.u32(value)),
    );
    e.set(
        this,
        PathingSearchRayCast::max_step,
        float_global(e, MAX_STEP),
    );
    this
}

// Typed from 006e6280
/// `PathingSearchRayCast::`scalar deleting destructor'` (Xbox PDB): the destructor
/// ([`destruct`]), then `operator delete` when bit 0 of `flags` is set. Returns `this`. `RET 4`.
pub fn scalar_delete(
    e: &mut Engine,
    this: Ptr<PathingSearchRayCast>,
    flags: u32,
) -> Ptr<PathingSearchRayCast> {
    typed_call!(FAMILY, 0x006e_62b0, destruct(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006e62b0
/// Unnamed in the engine map; by its body `PathingSearchRayCast`'s destructor: stores the vtable
/// and destroys the goal, then the start location.
pub fn destruct(e: &mut Engine, this: Ptr<PathingSearchRayCast>) {
    e.mem.set_u32(this.addr(), VTABLE);
    e.call(
        LOCATION_DESTROY,
        &args![this.at(PathingSearchRayCast::goal_location)],
    );
    e.call(
        LOCATION_DESTROY,
        &args![this.at(PathingSearchRayCast::start_location)],
    );
}

// Typed from 006e6320
/// `PathingSearchRayCast::BuildPath` (Xbox PDB): takes the request's type and initial pathing
/// request, sets the path's type, the actor radius (the request's, at least 32.0) and clears the
/// cast count. `RCRT_NOMESH` builds the no-mesh path ([`build_no_mesh_path`]); the other types
/// copy the goal and set the bounds from the edges ([`edge_bounds`]). Without ray casts
/// ([`init_ray_casts`]) the result is `RCP_FAILED`. While fewer than 10 casts were made and edges
/// remain, casts between the goal and the first edge (goal to edge for `RCRT_START`, edge to goal
/// otherwise); on a hit the goal and a point near the edge become the nodes (`RCP_SUCCESS`,
/// `RCP_FAILED` without the edge's navmesh, which also clears the edges); on a miss the edge is
/// removed ([`remove_edge`]) and the result is `RCP_NONE`, or `RCP_FAILED` once no edge is left.
/// The ray cast data is released ([`release_ray_casts`]) and the path's result returned.
/// `RET 8`.
pub fn build_path(
    e: &mut Engine,
    this: Ptr<PathingSearchRayCast>,
    request: Ptr<RayCastPathRequest>,
    path: Ptr<RayCastPath>,
) -> u32 {
    let kind = e.get(request, RayCastPathRequest::e_type);
    e.set(this, PathingSearchRayCast::e_type, kind);
    let initial = e.get(request, RayCastPathRequest::initial_request);
    e.set(this, PathingSearchRayCast::request, initial);
    let kind = e.get(this, PathingSearchRayCast::e_type);
    e.set(path, RayCastPath::e_type, kind);
    let max_step = float_global(e, MAX_STEP);
    let radius = to_float(typed_call!(
        FAMILY,
        0x0069_ef80,
        super::search::request_radius(e, initial)
    ));
    let radius = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, radius, max_step)
    );
    e.set(this, PathingSearchRayCast::actor_radius, radius);
    e.set(this, PathingSearchRayCast::ray_cast_count, 0);

    e.with_stack(BUILD_PATH_FRAME, |e, frame| {
        let l = |off: u32| local(frame, BUILD_PATH_FRAME, off);
        let goal = this.at(PathingSearchRayCast::goal_location);
        let edges = request.at(RayCastPathRequest::edges);
        match e.get(request, RayCastPathRequest::e_type) {
            RCRT_START | RCRT_GOAL => {
                typed_call!(
                    FAMILY,
                    0x006d_cce0,
                    super::location::assign(e, goal, request.at(RayCastPathRequest::goal_location))
                );
                typed_call!(FAMILY, 0x006e_7230, edge_bounds(e, this, edges));
            }
            RCRT_NOMESH => return build_no_mesh_path(e, this, request, path, frame),
            _ => {}
        }
        if !typed_call!(FAMILY, 0x006e_6c00, init_ray_casts(e, this)) {
            return RCP_FAILED;
        }
        e.set(this, PathingSearchRayCast::ray_cast_count, 0);
        while e.get(this, PathingSearchRayCast::ray_cast_count) < 10
            && !e.call(IS_EMPTY, &args![edges]).bool()
        {
            let found = if e.get(this, PathingSearchRayCast::e_type) == RCRT_START {
                let edge = e.call(FIRST_EDGE, &args![edges]).u32() + EDGE_LOCATION;
                let to = position(e, goal.addr(), l(0x180));
                typed_call!(
                    FAMILY,
                    0x006e_6e40,
                    stepped_cast(e, this, Ptr::new(to), Ptr::new(edge))
                )
            } else {
                let to = position(e, goal.addr(), l(0x18c));
                let edge = e.call(FIRST_EDGE, &args![edges]).u32() + EDGE_LOCATION;
                typed_call!(
                    FAMILY,
                    0x006e_6e40,
                    stepped_cast(e, this, Ptr::new(edge), Ptr::new(to))
                )
            };
            if found {
                add_edge_nodes(e, this, edges.addr(), path, frame);
                break;
            }
            typed_call!(FAMILY, 0x006e_7500, remove_edge(e, edges, 0, true));
            if e.call(IS_EMPTY, &args![edges]).bool() {
                e.set(path, RayCastPath::result, RCP_FAILED);
                break;
            }
            e.set(path, RayCastPath::result, RCP_NONE);
        }
        typed_call!(FAMILY, 0x006e_6db0, release_ray_casts(e, this));
        e.get(path, RayCastPath::result)
    })
}

// Typed from 006e6ae0
/// Unnamed in the engine map: builds the ray cast cache over the bounds: an AABB of `bounds_min`/
/// `bounds_max` as Havok vectors, then on the Havok world of the request's origin cell: the
/// world's lock, the world object's (virtual +0x60 sized) cache from `006e7620(size, 0)` into
/// `cache`, virtual +0x68 `(aabb, cache)`, and the lock again.
pub fn build_cache(e: &mut Engine, this: Ptr<PathingSearchRayCast>) {
    e.with_stack(0x20, |e, aabb| {
        e.call(AABB_CONSTRUCT, &args![aabb]);
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e00,
            crate::dispatch::math::havok_vector(e, aabb, this.at(PathingSearchRayCast::bounds_min))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e00,
            crate::dispatch::math::havok_vector(
                e,
                aabb.byte_add(0x10),
                this.at(PathingSearchRayCast::bounds_max)
            )
        );
        let request = e.get(this, PathingSearchRayCast::request);
        let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
        let cell = typed_call!(
            FAMILY,
            0x006d_d4f0,
            super::location::cell(e, Ptr::new(origin))
        );
        let world = e.call(CELL_HAVOK_WORLD, &args![cell]).u32();
        e.call(WORLD_LOCK, &args![world]);
        let inner = e.call(WORLD_INNER, &args![world]).u32();
        let object = e.call(WORD_AT_58, &args![inner]).u32();
        let size = e.vcall(object, 0x60, &args![]).u32();
        let cache = typed_call!(
            FAMILY,
            0x006e_7620,
            super::search::thread_heap_alloc(e, size, 0)
        );
        e.set(this, PathingSearchRayCast::cache, Ptr::new(cache));
        let inner = e.call(WORLD_INNER, &args![world]).u32();
        let object = e.call(WORD_AT_58, &args![inner]).u32();
        let cache = e.get(this, PathingSearchRayCast::cache);
        e.vcall(object, 0x68, &args![aabb, cache]);
        e.call(WORLD_LOCK, &args![world]);
    });
}

// Typed from 006e6bd0
/// Unnamed in the engine map: frees the cache (`005e0b60`) and clears `cache`.
pub fn free_cache(e: &mut Engine, this: Ptr<PathingSearchRayCast>) {
    let cache = e.get(this, PathingSearchRayCast::cache);
    e.call(CACHE_FREE, &args![cache]);
    e.set(this, PathingSearchRayCast::cache, Ptr::NULL);
}

// Typed from 006e6c00
/// `PathingSearchRayCast::InitRayCasts` (Xbox PDB): fails without a cell at the request's origin
/// or without its Havok world (kept in `havok_world`). Otherwise builds a filter word
/// (`008c71b0(0)`, `004a39f0(0x26)`, `0059ce80(3)`), the cache ([`build_cache`]), the pick data
/// (0xB0 bytes, 16-aligned; `004a3f70(filter)`, `00500a20(cache)`) and the collector (0x70 bytes,
/// 16-aligned), hands the collector to the pick data (`0059ceb0`) and succeeds.
pub fn init_ray_casts(e: &mut Engine, this: Ptr<PathingSearchRayCast>) -> bool {
    let request = e.get(this, PathingSearchRayCast::request);
    let origin = e.call(REQUEST_ORIGIN, &args![request]).u32();
    let cell = typed_call!(
        FAMILY,
        0x006d_d4f0,
        super::location::cell(e, Ptr::new(origin))
    );
    if cell == 0 {
        return false;
    }
    let world = e.call(CELL_HAVOK_WORLD, &args![cell]).u32();
    e.set(this, PathingSearchRayCast::havok_world, Ptr::new(world));
    if e.get(this, PathingSearchRayCast::havok_world).is_null() {
        return false;
    }
    e.with_stack(4, |e, filter| {
        typed_call!(
            crate::dispatch::FAMILY,
            0x008c_71b0,
            crate::dispatch::refs::store_word(e, filter, 0u32)
        );
        e.call(FILTER_MARK_26, &args![filter, 0x26u32]);
        e.call(FILTER_MARK_3, &args![filter, 3u32]);
        typed_call!(FAMILY, 0x006e_6ae0, build_cache(e, this));

        let block = e.call(ALIGNED_ALLOCATE, &args![0x10u32, 0xb0u32]).u32();
        let place = e.call(PLACEMENT, &args![0xb0u32, block]).u32();
        let pick = if place != 0 {
            e.call(PICK_DATA_CONSTRUCT, &args![place]).u32()
        } else {
            0
        };
        e.set(this, PathingSearchRayCast::pick_data, Ptr::new(pick));
        let pick = e.get(this, PathingSearchRayCast::pick_data);
        let word = e.mem.u32(filter.addr());
        e.call(PICK_DATA_SET_FILTER, &args![pick, word]);
        let pick = e.get(this, PathingSearchRayCast::pick_data);
        let cache = e.get(this, PathingSearchRayCast::cache);
        typed_call!(
            crate::forms::FAMILY,
            0x0050_0a20,
            crate::forms::terminal::set_password(e, pick.addr(), cache.addr())
        );

        let block = e.call(ALIGNED_ALLOCATE, &args![0x10u32, 0x70u32]).u32();
        let place = e.call(PLACEMENT, &args![0x70u32, block]).u32();
        let collector = if place != 0 {
            e.call(COLLECTOR_CONSTRUCT, &args![place]).u32()
        } else {
            0
        };
        e.set(this, PathingSearchRayCast::collector, Ptr::new(collector));
        let pick = e.get(this, PathingSearchRayCast::pick_data);
        let collector = e.get(this, PathingSearchRayCast::collector);
        e.call(PICK_DATA_GIVE_COLLECTOR, &args![pick, collector]);
        true
    })
}

// Typed from 006e6db0
/// Unnamed in the engine map: releases the ray cast data: the cache ([`free_cache`]), the
/// collector (virtual +4 with 0, then the aligned free) and the pick data (aligned free),
/// clearing each pointer.
pub fn release_ray_casts(e: &mut Engine, this: Ptr<PathingSearchRayCast>) {
    typed_call!(FAMILY, 0x006e_6bd0, free_cache(e, this));
    let collector = e.get(this, PathingSearchRayCast::collector);
    if !collector.is_null() {
        e.vcall(collector.addr(), 4, &args![0u32]);
        let collector = e.get(this, PathingSearchRayCast::collector);
        e.call(ALIGNED_FREE, &args![collector]);
        e.set(this, PathingSearchRayCast::collector, Ptr::NULL);
    }
    let pick = e.get(this, PathingSearchRayCast::pick_data);
    if !pick.is_null() {
        e.call(ALIGNED_FREE, &args![pick]);
        e.set(this, PathingSearchRayCast::pick_data, Ptr::NULL);
    }
}

// Typed from 006e6e40
/// Unnamed in the engine map: casts from `start` toward `end` in steps of the actor radius: the
/// direction is `end - start` unitized, the step count its length / `actor_radius` truncated
/// (`_ftol2_sse`, the quotient at the running thread's precision). Each step casts (`006e6f90`)
/// from the current point to the point one radius further at the current height and continues
/// from the hit point; a failed step fails. The last cast goes to `end` at the current height; it
/// succeeds when its hit point is less than 64.0 (`010240c0`) above or below `end` (NaN fails).
/// `RET 8`.
pub fn stepped_cast(e: &mut Engine, this: Ptr<PathingSearchRayCast>, start: Ptr, end: Ptr) -> bool {
    e.with_stack(STEP_FRAME, |e, frame| {
        let l = |off: u32| local(frame, STEP_FRAME, off);
        let radius_at = this.addr() + PathingSearchRayCast::actor_radius.off;
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(e, end.cast(), Ptr::<NiPoint3>::new(l(0x38)), start.cast())
        );
        let length = e.call(UNITIZE, &args![l(0x38)]).f32();
        e.mem.set_f32(l(0x2c), length);
        let radius = e.mem.f32(radius_at);
        // The path code can run at 24 or at 53 bits, so the quotient goes by the running
        // thread's control word.
        let quotient = if float_precision() {
            (real::<f32>(length) / real::<f32>(radius)).wide()
        } else {
            (real::<f64>(length) / real::<f64>(radius)).wide()
        };
        let chopped = typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, quotient)
        );
        let steps = low_word(chopped as i64) as i32;
        copy_point(e, start.cast(), Ptr::<NiPoint3>::new(l(0x10)));
        let mut i = 0i32;
        while i < steps {
            let radius = e.mem.f32(radius_at);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_bb20,
                crate::dispatch::math::times(
                    e,
                    Ptr::<NiPoint3>::new(l(0x38)),
                    Ptr::<NiPoint3>::new(l(0x60)),
                    radius
                )
            );
            typed_call!(
                FAMILY,
                0x0043_9e90,
                super::point::add(
                    e,
                    Ptr::<NiPoint3>::new(l(0x10)),
                    Ptr::<NiPoint3>::new(l(0x54)),
                    Ptr::<NiPoint3>::new(l(0x60))
                )
            );
            e.mem.set_u32(l(0x4c), e.mem.u32(l(0x8)));
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, l(0x48)));
            if !e
                .call(RAY_CAST_STEP, &args![this, l(0x10), l(0x54), l(0x48)])
                .bool()
            {
                return false;
            }
            copy_point(
                e,
                Ptr::<NiPoint3>::new(l(0x48)),
                Ptr::<NiPoint3>::new(l(0x10)),
            );
            i = i.wrapping_add(1);
        }
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, l(0x1c)));
        copy_point(e, end.cast(), Ptr::<NiPoint3>::new(l(0x28)));
        e.mem.set_u32(l(0x20), e.mem.u32(l(0x8)));
        if !e
            .call(RAY_CAST_STEP, &args![this, l(0x10), l(0x28), l(0x1c)])
            .bool()
        {
            return false;
        }
        let a = e.mem.f32(l(0x14));
        let b = e.mem.f32(end.addr() + 8);
        // One subtraction stored to a float, at the running thread's precision.
        let difference = if float_precision() {
            float(real::<f32>(a) - real::<f32>(b))
        } else {
            float(real::<f64>(a) - real::<f64>(b))
        };
        let height = f64::from(typed_call!(
            FAMILY,
            0x0040_8840,
            super::point::abs(e, difference)
        ));
        let limit = double_global(e, MAX_HEIGHT_DIFFERENCE);
        height < limit
    })
}

// Typed from 006e7190
/// Unnamed in the engine map: one ray cast from `start` to `end`: resets the pick data's result
/// (+0x30, `0062a2b0`) and the collector (`0062a290`), counts the cast, sets both points and
/// casts through the Havok world's virtual +0xC8 with the pick data; succeeds when that reports
/// no hit. `RET 8`.
pub fn single_cast(e: &mut Engine, this: Ptr<PathingSearchRayCast>, start: Ptr, end: Ptr) -> bool {
    let pick = e.get(this, PathingSearchRayCast::pick_data);
    e.call(PICK_RESULT_RESET, &args![pick.addr() + 0x30]);
    let collector = e.get(this, PathingSearchRayCast::collector);
    e.call(COLLECTOR_RESET, &args![collector]);
    let count = e.get(this, PathingSearchRayCast::ray_cast_count);
    e.set(
        this,
        PathingSearchRayCast::ray_cast_count,
        count.wrapping_add(1),
    );
    let pick = e.get(this, PathingSearchRayCast::pick_data);
    e.call(PICK_DATA_SET_FROM, &args![pick, start]);
    let pick = e.get(this, PathingSearchRayCast::pick_data);
    e.call(PICK_DATA_SET_TO, &args![pick, end]);
    let pick = e.get(this, PathingSearchRayCast::pick_data);
    let world = e.get(this, PathingSearchRayCast::havok_world);
    !e.vcall(world.addr(), 0xc8, &args![pick]).bool()
}

// Typed from 006e7230
/// Unnamed in the engine map: sets the bounds around the edges' points and the goal: starts from
/// `FLT_MAX` (`01016970`) / `-FLT_MAX` (`01015f5c`), then each component of each edge's point
/// (+0x0C) and of the goal's position goes through `0040ebd0` into `bounds_min` and `00404010`
/// into `bounds_max`. `RET 4`.
pub fn edge_bounds(e: &mut Engine, this: Ptr<PathingSearchRayCast>, edges: Ptr<SimpleArray>) {
    e.with_stack(0x68, |e, frame| {
        let l = |off: u32| local(frame, 0x68, off);
        let min_at = this.at(PathingSearchRayCast::bounds_min).addr();
        let max_at = this.at(PathingSearchRayCast::bounds_max).addr();
        let largest = float_global(e, LARGEST);
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, l(0x10), largest, largest, largest)
        );
        copy_point(
            e,
            Ptr::<NiPoint3>::new(l(0x10)),
            this.at(PathingSearchRayCast::bounds_min),
        );
        let lowest = float_global(e, LOWEST);
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, l(0x1c), lowest, lowest, lowest)
        );
        copy_point(
            e,
            Ptr::<NiPoint3>::new(l(0x1c)),
            this.at(PathingSearchRayCast::bounds_max),
        );

        let mut i = 0u32;
        while i < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, edges)) {
            for (max, at) in [
                (false, min_at),
                (false, min_at + 4),
                (false, min_at + 8),
                (true, max_at),
                (true, max_at + 4),
                (true, max_at + 8),
            ] {
                let component = (at - min_at) % 0xc;
                combine_bound(e, max, at, |e| {
                    e.call(EDGE_AT, &args![edges, i]).u32() + EDGE_LOCATION + component
                });
            }
            i = i.wrapping_add(1);
        }

        let goal = this.at(PathingSearchRayCast::goal_location).addr();
        for (max, at, local_off) in [
            (false, min_at, 0x28),
            (false, min_at + 4, 0x34),
            (false, min_at + 8, 0x40),
            (true, max_at, 0x4c),
            (true, max_at + 4, 0x58),
            (true, max_at + 8, 0x64),
        ] {
            let component = (at - min_at) % 0xc;
            combine_bound(e, max, at, |e| position(e, goal, l(local_off)) + component);
        }
    });
}

// Typed from 006e7500
/// Unnamed in the engine map: removes element `index` from an array of 0x18-byte elements (the
/// `Edges`). With `shrink` and when the array should shrink (`006f3170`), the elements move into
/// a new buffer of the shrunk capacity (`00869600`, allocated through vtable slot +4): the ones
/// before `index`, then, after destroying the removed one, `size - 1` elements from after it,
/// and the old buffer is freed. Otherwise the removed element is destroyed and the rest moved
/// down. `size` decreases by one. `RET 8`.
pub fn remove_edge(e: &mut Engine, this: Ptr<SimpleArray>, index: u32, shrink: bool) {
    let offset = index.wrapping_mul(EDGE_SIZE);
    if shrink
        && typed_call!(
            FAMILY,
            0x006f_3170,
            super::search::smoother_array_should_shrink(e, this)
        )
    {
        let capacity = e.call(SHRUNK_CAPACITY, &args![this]).u32();
        let buffer = e.vcall(this.addr(), 4, &args![capacity]).u32();
        let old = e.get(this, SimpleArray::data);
        typed_call!(
            FAMILY,
            0x006d_0730,
            super::arrays::move_0730(e, this.cast(), buffer, old, index)
        );
        let old = e.get(this, SimpleArray::data);
        e.call(EDGES_DESTROY, &args![this, old.wrapping_add(offset), 1u32]);
        let size = e.get(this, SimpleArray::size);
        let old = e.get(this, SimpleArray::data);
        typed_call!(
            FAMILY,
            0x006d_0730,
            super::arrays::move_0730(
                e,
                this.cast(),
                buffer.wrapping_add(offset),
                old.wrapping_add(offset).wrapping_add(EDGE_SIZE),
                size.wrapping_sub(1)
            )
        );
        typed_call!(FAMILY, 0x006a_8500, super::search::free_data(e, this));
        e.set(this, SimpleArray::data, buffer);
        e.set(this, SimpleArray::capacity, capacity);
    } else {
        let buffer = e.get(this, SimpleArray::data);
        e.call(
            EDGES_DESTROY,
            &args![this, buffer.wrapping_add(offset), 1u32],
        );
        let size = e.get(this, SimpleArray::size);
        let buffer = e.get(this, SimpleArray::data);
        typed_call!(
            FAMILY,
            0x006d_0730,
            super::arrays::move_0730(
                e,
                this.cast(),
                buffer.wrapping_add(offset),
                buffer.wrapping_add(offset).wrapping_add(EDGE_SIZE),
                size.wrapping_sub(index).wrapping_sub(1)
            )
        );
    }
    let size = e.get(this, SimpleArray::size);
    e.set(this, SimpleArray::size, size.wrapping_sub(1));
}
