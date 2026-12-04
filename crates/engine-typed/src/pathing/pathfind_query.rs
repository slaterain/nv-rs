//! The pathfind unit's query functions (`Pathfind`): the cover request's accessors (`Threat`,
//! `fActorCrouchHeight` and the five flag bytes), the `PathingCoverLocation` constructor at a navmesh
//! point and its three-point setter, and the navmesh queries: `Pathing::FindClosestPointOnNavmesh`,
//! `Pathing::FindPointOnNavMesh`, `Pathing::CheckLineOfSight` (both forms) and the triangle walk
//! `Pathing::CheckLineOfSight_ov3` (`fn_006d74c0`).
//!
//! The walk keeps its locals on a stack frame at the same `EBP`-relative offsets the translation
//! uses ([`with_frame`]). The one float chain (`FindPointOnNavMesh`'s circle offset,
//! `radius * radius - x * x` stored to a `float`) is written once over [`Real`] and run at the
//! running thread's precision.

use super::layout::{MeshEdge, NavMesh, PathingCoverLocation, PathingLocation, Point2};
use super::{float, real, FAMILY};
use crate::culling::layout::NiPoint3;
use crate::extra_data;
use crate::native::{float_precision, Real};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

// ---------------------------------------------------------------------------
// Callees and data (the ones already native are called with `typed_call!`)
// ---------------------------------------------------------------------------

/// The scope timer `Pathing::FindClosestPointOnNavmesh` opens (`ECX` = the timer, stack: kind, 1,
/// source file name, line); closed by [`TIMER_SCOPE_DESTROY`].
const TIMER_SCOPE_CONSTRUCT: u32 = 0x0040_4eb0;
const TIMER_SCOPE_DESTROY: u32 = 0x0040_4ee0;
/// The timer kind the solver passes.
const TIMER_SCOPE_KIND: u32 = 0x2d;
const PATHFIND_SOURCE_FILE_NAME: u32 = 0x0106_cb70;

/// `ECX` = location, stack (position, navmesh info, triangle `u16`): constructs a location on a
/// navmesh triangle.
const LOCATION_CONSTRUCT_FROM_MESH_POINT: u32 = 0x006d_d010;
/// `ECX` = location: its destructor.
const LOCATION_DESTRUCT: u32 = 0x004f_f7e0;
/// `ECX` = location, stack (flag): `PathingLocation::ResolveNavMeshInfo` (Xbox PDB), returns
/// whether the location has navmesh info.
const LOCATION_RESOLVE_NAVMESH_INFO: u32 = 0x006d_d6f0;
/// `ECX` = location: `PathingLocation::ResolveToClosestNavmeshAndTriangle` (Xbox PDB), returns
/// whether it found one.
const LOCATION_RESOLVE_CLOSEST: u32 = 0x006d_dc00;
/// `ECX` = location, stack (out): copies the position (+4) to `out`, returns `out`.
const LOCATION_COPY_POSITION: u32 = 0x005c_3420;
/// `ECX` = location, stack (navmesh info): stores it.
const LOCATION_SET_NAVMESH_INFO: u32 = 0x006d_d3e0;
/// `ECX` = location, stack (triangle): stores it.
const LOCATION_SET_TRIANGLE: u32 = 0x006d_d4d0;
/// `ECX` = location, stack (position): `PathingLocation::SetLocation` (Xbox PDB).
const LOCATION_SET_POSITION: u32 = 0x006d_d460;
/// `cdecl (min, max)`, `float` in `ST0`: a random number in the range.
const RANDOM_FLOAT: u32 = 0x0047_6b70;
/// `ECX` = navmesh, stack (point, radius, out): whether it finds a point near `point` and stores
/// it in `out`.
const NAVMESH_PROBE_A: u32 = 0x0069_7c10;
/// `ECX` = navmesh, stack (point, 0): whether the point is acceptable.
const NAVMESH_PROBE_B: u32 = 0x0069_7670;
/// `cdecl (this, other)`: `fn_006d7a20` of the translated unit — whether the first words of two
/// `NiPointer` holders differ (`00631820`).
const HOLDERS_DIFFER: u32 = 0x006d_7a20;

/// The vtable `fn_006d6e50` stores in a `PathingCoverLocation`.
const PATHING_COVER_LOCATION_VTABLE: u32 = 0x0106_cbc0;

// ---------------------------------------------------------------------------
// Frame and scope helpers
// ---------------------------------------------------------------------------

/// Runs `body` with a zeroed frame of the size the function reserves (`locals`) plus slack,
/// passing the frame's `EBP`: the local at `EBP + offset` is `ebp.wrapping_add(offset as u32)`
/// (the offsets are negative for locals), exactly as the translated `with_frame` does.
fn with_frame<R>(e: &mut Engine, locals: u32, body: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(locals + 0x80, |e, block| {
        body(e, block.addr() + locals + 0x40)
    })
}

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

/// The navmesh pointer held by the `NiPointer` at `holder`.
#[inline(always)]
fn holder_mesh(e: &mut Engine, holder: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder))
}

// Superseded at 006d6d60 by pathfind_request_fields::copy_threat (kept for its callers).
/// Copies the request's `Threat` (+0xB0, three floats) to `out`; returns `out`.
pub fn fn_006d6d60(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    copy_words(e, out.addr(), this.addr() + 0xb0, 3);
    out
}

// Superseded at 006d6d90 by pathfind_request_fields::crouch_height (kept for its callers).
/// The request's `fActorCrouchHeight` (+0xC0).
pub fn fn_006d6d90(e: &mut Engine, this: Ptr) -> f32 {
    e.mem.f32(this.addr() + 0xc0)
}

// Superseded at 006d6db0 by pathfind_request_fields::can_crouch (kept for its callers).
/// The request's `bCanCrouch` (+0xCC).
pub fn fn_006d6db0(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0xcc)
}

// Superseded at 006d6dd0 by pathfind_los_fields::find_both_sides (kept for its callers).
/// The request's `bFindBothSides` (+0xCD).
pub fn fn_006d6dd0(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0xcd)
}

// Superseded at 006d6df0 by pathfind_los_fields::find_behind_target (kept for its callers).
/// The request's `bFindBehindTarget` (+0xCE).
pub fn fn_006d6df0(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0xce)
}

// Superseded at 006d6e10 by pathfind_los_fields::sort_farthest_first (kept for its callers).
/// The request's `bSortFarthestFirst` (+0xCF).
pub fn fn_006d6e10(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0xcf)
}

// Superseded at 006d6e30 by pathfind_los_fields::hide_cover (kept for its callers).
/// The request's `bHideCover` (+0xD1).
pub fn fn_006d6e30(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0xd1)
}

// Superseded at 006d6e50 by pathfind_cover_objects::cover_location_new_at (kept for its callers).
/// Constructor of a `PathingCoverLocation` (Xbox PDB) at a navmesh point: the `PathingLocation`
/// constructor for a position, navmesh info and triangle (`006dd010`), the derived vtable
/// (`0106cbc0`) and three default-constructed points at +0x28, +0x34 and +0x40. Returns `this`.
pub fn fn_006d6e50(
    e: &mut Engine,
    this: Ptr<PathingCoverLocation>,
    position: u32,
    info: u32,
    triangle: u16,
) -> Ptr<PathingCoverLocation> {
    e.call(
        LOCATION_CONSTRUCT_FROM_MESH_POINT,
        &args![this, position, info, triangle],
    );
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

// Superseded at 006d6ee0 by pathfind_cover::set_cover_points (kept for its callers).
/// Stores the three points of a `PathingCoverLocation` (the left vertex at +0x28, the right vertex
/// at +0x34 and the edge direction at +0x40) from the three points given.
pub fn fn_006d6ee0(
    e: &mut Engine,
    this: Ptr<PathingCoverLocation>,
    left: Ptr,
    right: Ptr,
    direction: Ptr,
) {
    copy_words(e, this.addr() + 0x28, left.addr(), 3);
    copy_words(e, this.addr() + 0x34, right.addr(), 3);
    copy_words(e, this.addr() + 0x40, direction.addr(), 3);
}

// Superseded at 006d6f80 by pathfind_solvers_c::find_closest_point_on_navmesh (kept for its callers).
/// `Pathing::FindClosestPointOnNavmesh` (Xbox PDB): the point of the navmesh closest to `point` in
/// a worldspace and cell. A location built from the three that already has navmesh info keeps the
/// point as it is. Otherwise the location is resolved to the closest navmesh and triangle and
/// `out` is that triangle's center. Fails when it cannot resolve one. The scope timer of line
/// 0x906 covers the call.
pub fn pathing_find_closest_point_on_navmesh(
    e: &mut Engine,
    worldspace: u32,
    cell: u32,
    point: Ptr,
    out: Ptr,
) -> bool {
    with_frame(e, 0x60, |e, ebp| {
        let at = |off: i32| ebp.wrapping_add(off as u32);
        let timer = at(-0x10);
        scope_enter(e, timer, 0x906);
        let location = at(-0x38);
        typed_call!(
            FAMILY,
            0x006d_cee0,
            super::location::new_at(
                e,
                Ptr::<PathingLocation>::new(location),
                point.addr(),
                cell,
                worldspace
            )
        );
        if e.call(LOCATION_RESOLVE_NAVMESH_INFO, &args![location, 0u32])
            .bool()
            && typed_call!(
                FAMILY,
                0x006d_d6a0,
                super::location::has_triangle(e, Ptr::<PathingLocation>::new(location))
            )
        {
            copy_words(e, out.addr(), point.addr(), 3);
            e.call(LOCATION_DESTRUCT, &args![location]);
            scope_leave(e, timer);
            return true;
        }
        if e.call(LOCATION_RESOLVE_CLOSEST, &args![location]).bool() {
            let holder = at(-0x40);
            typed_call!(
                extra_data::FAMILY,
                0x0042_fb00,
                extra_data::arrays::navmesh_ptr_null(e, holder)
            );
            let triangle = at(-0x3c);
            if typed_call!(
                FAMILY,
                0x006d_d640,
                super::location::mesh_and_triangle(
                    e,
                    Ptr::<PathingLocation>::new(location),
                    Ptr::new(holder),
                    Ptr::new(triangle)
                )
            ) {
                let navmesh = holder_mesh(e, holder);
                let center = typed_call!(
                    FAMILY,
                    0x0055_8220,
                    super::navmesh::center(
                        e,
                        Ptr::<NavMesh>::new(navmesh),
                        Ptr::<NiPoint3>::new(at(-0x50)),
                        e.mem.u16(triangle)
                    )
                )
                .addr();
                copy_words(e, out.addr(), center, 3);
                typed_call!(
                    extra_data::FAMILY,
                    0x0042_fa40,
                    extra_data::arrays::navmesh_ptr_drop(e, holder)
                );
                e.call(LOCATION_DESTRUCT, &args![location]);
                scope_leave(e, timer);
                return true;
            }
            typed_call!(
                extra_data::FAMILY,
                0x0042_fa40,
                extra_data::arrays::navmesh_ptr_drop(e, holder)
            );
        }
        e.call(LOCATION_DESTRUCT, &args![location]);
        scope_leave(e, timer);
        false
    })
}

// Typed from 006d7110
/// `Pathing::FindPointOnNavMesh` (Xbox PDB): a point of the navmesh within `radius` of `point` in
/// a worldspace and cell, stored in `out`.
///
/// When the location built from the three has no navmesh info or no navmesh
/// (`PathingLocation::GetNavMesh`), `out` is `point` plus a random planar offset: `x` in
/// `[-radius, radius]`, `y` in `[-s, s]` with `s = sqrt(radius * radius - x * x)` (the square
/// root wrapper `004019b0`), and always succeeds. Otherwise the navmesh is asked whether it has
/// a point near `point` within `radius` (`00697c10`) and whether that point is acceptable
/// (`00697670`, with 0); when either says no, the closest triangle for the point is used and
/// `out` is its center; if there is none the function fails.
pub fn pathing_find_point_on_nav_mesh(
    e: &mut Engine,
    worldspace: u32,
    cell: u32,
    point: Ptr,
    radius: f32,
    out: Ptr,
) -> bool {
    if float_precision() {
        find_point_on_nav_mesh::<f32>(e, worldspace, cell, point, radius, out)
    } else {
        find_point_on_nav_mesh::<f64>(e, worldspace, cell, point, radius, out)
    }
}

/// [`pathing_find_point_on_nav_mesh`] at the running thread's precision `R`: the random offset's
/// `radius * radius - x * x` chain keeps the exe's order, each step at `R` and the store rounded
/// to a `float`.
fn find_point_on_nav_mesh<R: Real>(
    e: &mut Engine,
    worldspace: u32,
    cell: u32,
    point: Ptr,
    radius: f32,
    out: Ptr,
) -> bool {
    with_frame(e, 0x80, |e, ebp| {
        let at = |off: i32| ebp.wrapping_add(off as u32);
        let location = at(-0x38);
        typed_call!(
            FAMILY,
            0x006d_cee0,
            super::location::new_at(
                e,
                Ptr::<PathingLocation>::new(location),
                point.addr(),
                cell,
                worldspace
            )
        );
        let mut has_navmesh = true;
        if !e
            .call(LOCATION_RESOLVE_NAVMESH_INFO, &args![location, 0u32])
            .bool()
        {
            has_navmesh = false;
        }
        let holder = at(-0x3c);
        typed_call!(
            extra_data::FAMILY,
            0x0042_fb00,
            extra_data::arrays::navmesh_ptr_null(e, holder)
        );
        if !typed_call!(
            FAMILY,
            0x006d_d610,
            super::location::mesh(e, Ptr::<PathingLocation>::new(location), Ptr::new(holder))
        ) {
            has_navmesh = false;
        }
        if !has_navmesh {
            let x = e.call(RANDOM_FLOAT, &args![-radius, radius]).f32();
            e.mem.set_f32(at(-0x40), x);
            let remaining =
                float(real::<R>(radius) * real::<R>(radius) - real::<R>(x) * real::<R>(x));
            e.mem.set_f32(at(-0x7c), remaining);
            let limit = typed_call!(FAMILY, 0x0040_19b0, super::point::root(e, remaining));
            e.mem.set_f32(at(-0x44), limit);
            let y = e.call(RANDOM_FLOAT, &args![-limit, limit]).f32();
            e.mem.set_f32(at(-0x44), y);
            let offset = typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, at(-0x58), x, y, 0.0f32)
            );
            let moved = typed_call!(
                FAMILY,
                0x0043_9e90,
                super::point::add(
                    e,
                    point.cast(),
                    Ptr::<NiPoint3>::new(at(-0x64)),
                    Ptr::<NiPoint3>::new(offset)
                )
            )
            .addr();
            copy_words(e, out.addr(), moved, 3);
            typed_call!(
                extra_data::FAMILY,
                0x0042_fa40,
                extra_data::arrays::navmesh_ptr_drop(e, holder)
            );
            e.call(LOCATION_DESTRUCT, &args![location]);
            return true;
        }
        let navmesh = holder_mesh(e, holder);
        let near = e
            .call(NAVMESH_PROBE_A, &args![navmesh, point, radius, out])
            .bool();
        let mut settled = false;
        if near {
            let navmesh = holder_mesh(e, holder);
            settled = e.call(NAVMESH_PROBE_B, &args![navmesh, out, 0u32]).bool();
        }
        if !settled {
            let triangle = at(-0x48);
            e.mem.set_u16(triangle, 0xffff);
            let flag = at(-0x49);
            e.mem.set_u8(flag, 0);
            let navmesh = holder_mesh(e, holder);
            if !typed_call!(
                FAMILY,
                0x0069_6cf0,
                super::navmesh::closest_triangle(
                    e,
                    Ptr::<NavMesh>::new(navmesh),
                    point.cast(),
                    Ptr::new(triangle),
                    Ptr::new(flag)
                )
            ) {
                typed_call!(
                    extra_data::FAMILY,
                    0x0042_fa40,
                    extra_data::arrays::navmesh_ptr_drop(e, holder)
                );
                e.call(LOCATION_DESTRUCT, &args![location]);
                return false;
            }
            let navmesh = holder_mesh(e, holder);
            let center = typed_call!(
                FAMILY,
                0x0055_8220,
                super::navmesh::center(
                    e,
                    Ptr::<NavMesh>::new(navmesh),
                    Ptr::<NiPoint3>::new(at(-0x74)),
                    e.mem.u16(triangle)
                )
            )
            .addr();
            copy_words(e, out.addr(), center, 3);
        }
        typed_call!(
            extra_data::FAMILY,
            0x0042_fa40,
            extra_data::arrays::navmesh_ptr_drop(e, holder)
        );
        e.call(LOCATION_DESTRUCT, &args![location]);
        true
    })
}

// Superseded at 006d7350 by pathfind_solvers_c::check_line_of_sight (kept for its callers).
/// `Pathing::CheckLineOfSight` (Xbox PDB): whether there is a line of sight from the location
/// `from` to the location `to`. A non-null `result` first receives a copy of `from` (it is
/// updated by the walk). When `to` has no navmesh info the answer is true only if `from` has none
/// either. Otherwise `fn_006d74c0` walks from `from` towards the position of `to`, given `to`'s
/// navmesh and triangle when `GetNavMeshAndTriangle` finds them (else no navmesh and triangle
/// 0xffff).
pub fn pathing_check_line_of_sight(
    e: &mut Engine,
    from: Ptr,
    to: Ptr,
    result: Ptr,
    filter: Ptr,
) -> bool {
    with_frame(e, 0x40, |e, ebp| {
        let at = |off: i32| ebp.wrapping_add(off as u32);
        if result.addr() != 0 {
            typed_call!(
                FAMILY,
                0x006d_cce0,
                super::location::assign(e, result.cast(), from.cast())
            );
        }
        if !e
            .call(LOCATION_RESOLVE_NAVMESH_INFO, &args![to, 0u32])
            .bool()
        {
            return !e
                .call(LOCATION_RESOLVE_NAVMESH_INFO, &args![from, 0u32])
                .bool();
        }
        let holder = at(-0x14);
        typed_call!(
            extra_data::FAMILY,
            0x0042_fb00,
            extra_data::arrays::navmesh_ptr_null(e, holder)
        );
        let triangle = at(-0x10);
        let found = if !typed_call!(
            FAMILY,
            0x006d_d640,
            super::location::mesh_and_triangle(e, to.cast(), Ptr::new(holder), Ptr::new(triangle))
        ) {
            let position = e.call(LOCATION_COPY_POSITION, &args![to, at(-0x24)]).u32();
            e.call(
                0x006d_74c0,
                &args![
                    from,
                    Ptr::<()>::new(position),
                    0u32,
                    0xffffu32,
                    result,
                    filter
                ],
            )
            .bool()
        } else {
            let navmesh = holder_mesh(e, holder);
            let position = e.call(LOCATION_COPY_POSITION, &args![to, at(-0x34)]).u32();
            e.call(
                0x006d_74c0,
                &args![
                    from,
                    Ptr::<()>::new(position),
                    navmesh,
                    e.mem.u16(triangle) as u32,
                    result,
                    filter
                ],
            )
            .bool()
        };
        typed_call!(
            extra_data::FAMILY,
            0x0042_fa40,
            extra_data::arrays::navmesh_ptr_drop(e, holder)
        );
        found
    })
}

// Superseded at 006d7490 by pathfind_misc::check_line_of_sight (kept for its callers).
/// `Pathing::CheckLineOfSight_ov2` (Xbox PDB): `fn_006d74c0` with no target navmesh and triangle
/// 0xffff.
pub fn pathing_check_line_of_sight_ov2(
    e: &mut Engine,
    from: Ptr,
    to: Ptr,
    result: Ptr,
    filter: Ptr,
) -> bool {
    e.call(
        0x006d_74c0,
        &args![from, to, 0u32, 0xffffu32, result, filter],
    )
    .bool()
}

// Typed from 006d74c0
/// `Pathing::CheckLineOfSight_ov3` (Xbox PDB): walks the navmesh triangles from the location
/// `start` along the segment to the position `end`.
///
/// A non-null `result` first receives a copy of `start`; it ends up at the last place reached.
/// Without navmesh info for `start` the answer is whether `target_navmesh` is null. The walk
/// keeps a 2D hit point and the current triangle: `00698060` gives the edge of the current
/// triangle the segment leaves through (-1 when the end lies inside); `0068f3b0` finds the
/// triangle across it (the navmesh may change; `fn_006d7a20` tells, and then the hit point is
/// recomputed on the new edge with `006ba3d0`); the optional `filter` object (its virtual slot 0,
/// called with copies of the two edge references) may refuse the crossing, as may an edge whose
/// extra info is 1. A refused crossing fails and puts `result` at the current triangle, with the
/// hit point and the triangle center's height. When the end is reached: without a target the
/// answer is true and `result` is the end position in the current triangle; with a target
/// navmesh and triangle the walk must have ended in exactly that one.
#[allow(clippy::too_many_lines)]
pub fn fn_006d74c0(
    e: &mut Engine,
    start: Ptr,
    end: Ptr,
    target_navmesh: u32,
    target_triangle: u32,
    result: Ptr,
    filter: Ptr,
) -> bool {
    with_frame(e, 0x120, |e, ebp| {
        let at = |off: i32| ebp.wrapping_add(off as u32);
        if result.addr() != 0 {
            typed_call!(
                FAMILY,
                0x006d_cce0,
                super::location::assign(e, result.cast(), start.cast())
            );
        }
        if !e
            .call(LOCATION_RESOLVE_NAVMESH_INFO, &args![start, 0u32])
            .bool()
        {
            return target_navmesh == 0;
        }
        let start_holder = at(-0x38);
        typed_call!(
            extra_data::FAMILY,
            0x0042_fb00,
            extra_data::arrays::navmesh_ptr_null(e, start_holder)
        );
        let start_triangle = at(-0x14);
        if !typed_call!(
            FAMILY,
            0x006d_d640,
            super::location::mesh_and_triangle(
                e,
                start.cast(),
                Ptr::new(start_holder),
                Ptr::new(start_triangle)
            )
        ) {
            typed_call!(
                extra_data::FAMILY,
                0x0042_fa40,
                extra_data::arrays::navmesh_ptr_drop(e, start_holder)
            );
            return false;
        }
        let position = e
            .call(LOCATION_COPY_POSITION, &args![start, at(-0x94)])
            .u32();
        let start_y = e.mem.f32(position + 4);
        let position = e
            .call(LOCATION_COPY_POSITION, &args![start, at(-0xa0)])
            .u32();
        let start_x = e.mem.f32(position);
        let start_2d = at(-0x30);
        e.call(0x0045_2dc0, &args![start_2d, start_x, start_y]);
        let end_y = e.mem.f32(end.addr() + 4);
        let end_x = e.mem.f32(end.addr());
        let end_2d = at(-0x28);
        e.call(0x0045_2dc0, &args![end_2d, end_x, end_y]);
        let hit = at(-0x1c);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, hit));
        let holder = at(-0x10);
        typed_call!(
            extra_data::FAMILY,
            0x0042_fa20,
            extra_data::arrays::navmesh_ptr_copy_new(e, holder, start_holder)
        );
        let current_triangle = at(-0x20);
        let triangle = e.mem.u16(start_triangle);
        e.mem.set_u16(current_triangle, triangle);
        let navmesh = holder_mesh(e, holder);
        let mut edge = typed_call!(
            FAMILY,
            0x0069_8060,
            super::navmesh::triangle_edge(
                e,
                Ptr::<NavMesh>::new(navmesh),
                triangle,
                -1,
                Ptr::<Point2>::new(start_2d),
                Ptr::<Point2>::new(end_2d),
                Ptr::<Point2>::new(hit)
            )
        );
        let next_holder = at(-0x48);
        let next_triangle = at(-0x40);
        let next_edge = at(-0x44);
        while edge != -1 {
            typed_call!(
                extra_data::FAMILY,
                0x0042_fb00,
                extra_data::arrays::navmesh_ptr_null(e, next_holder)
            );
            let triangle = e.mem.u16(current_triangle);
            let navmesh = holder_mesh(e, holder);
            let mut crossed = typed_call!(
                FAMILY,
                0x0068_f3b0,
                super::navmesh::matching_edge_held(
                    e,
                    Ptr::<NavMesh>::new(navmesh),
                    triangle,
                    edge,
                    Ptr::new(next_holder),
                    Ptr::new(next_triangle),
                    Ptr::new(next_edge)
                )
            );
            if crossed && filter.addr() != 0 {
                let triangle = e.mem.u16(current_triangle);
                let navmesh = holder_mesh(e, holder);
                let from_edge = at(-0x54);
                typed_call!(
                    FAMILY,
                    0x0069_a6c0,
                    super::pov::mesh_edge_set(
                        e,
                        Ptr::<MeshEdge>::new(from_edge),
                        navmesh,
                        triangle,
                        edge as u32
                    )
                );
                let navmesh = holder_mesh(e, next_holder);
                let to_edge = at(-0x60);
                let next_triangle_value = e.mem.u16(next_triangle);
                let next_edge_value = e.mem.u32(next_edge);
                typed_call!(
                    FAMILY,
                    0x0069_a6c0,
                    super::pov::mesh_edge_set(
                        e,
                        Ptr::<MeshEdge>::new(to_edge),
                        navmesh,
                        next_triangle_value,
                        next_edge_value
                    )
                );
                // The filter takes both references by value: copies of the references, the one
                // for the source edge on top.
                let to_copy = at(-0x110);
                let from_copy = at(-0x11c);
                typed_call!(
                    FAMILY,
                    0x006c_4350,
                    super::pov::mesh_edge_new(
                        e,
                        Ptr::<MeshEdge>::new(to_copy),
                        Ptr::<MeshEdge>::new(to_edge)
                    )
                );
                typed_call!(
                    FAMILY,
                    0x006c_4350,
                    super::pov::mesh_edge_new(
                        e,
                        Ptr::<MeshEdge>::new(from_copy),
                        Ptr::<MeshEdge>::new(from_edge)
                    )
                );
                let mut words = Vec::new();
                for i in 0..3 {
                    words.push(e.mem.u32(from_copy + 4 * i));
                }
                for i in 0..3 {
                    words.push(e.mem.u32(to_copy + 4 * i));
                }
                crossed = e.vcall(filter.addr(), 0, &words).bool();
            }
            if crossed {
                let triangle = e.mem.u16(current_triangle);
                let navmesh = holder_mesh(e, holder);
                let info = typed_call!(
                    FAMILY,
                    0x0068_f230,
                    super::navmesh::edge_info(e, Ptr::<NavMesh>::new(navmesh), triangle, edge)
                );
                if info != 0 && e.mem.u32(info) == 1 {
                    crossed = false;
                }
            }
            if !crossed {
                if result.addr() != 0 {
                    let navmesh = holder_mesh(e, holder);
                    let info = typed_call!(
                        FAMILY,
                        0x0068_efb0,
                        super::navmesh::info(e, Ptr::<NavMesh>::new(navmesh))
                    );
                    e.call(LOCATION_SET_NAVMESH_INFO, &args![result, info]);
                    let triangle = e.mem.u16(current_triangle) as u32;
                    e.call(LOCATION_SET_TRIANGLE, &args![result, triangle]);
                    let triangle = e.mem.u16(current_triangle);
                    let navmesh = holder_mesh(e, holder);
                    let center = typed_call!(
                        FAMILY,
                        0x0055_8220,
                        super::navmesh::center(
                            e,
                            Ptr::<NavMesh>::new(navmesh),
                            Ptr::<NiPoint3>::new(at(-0xc8)),
                            triangle
                        )
                    )
                    .addr();
                    let center_height = e.mem.f32(center + 8);
                    let hit_y = e.mem.f32(hit + 4);
                    let hit_x = e.mem.f32(hit);
                    let place = typed_call!(
                        leaf::FAMILY,
                        0x0041_6870,
                        leaf::point3_new(e, at(-0xbc), hit_x, hit_y, center_height)
                    );
                    e.call(LOCATION_SET_POSITION, &args![result, place]);
                }
                typed_call!(
                    extra_data::FAMILY,
                    0x0042_fa40,
                    extra_data::arrays::navmesh_ptr_drop(e, next_holder)
                );
                typed_call!(
                    extra_data::FAMILY,
                    0x0042_fa40,
                    extra_data::arrays::navmesh_ptr_drop(e, holder)
                );
                typed_call!(
                    extra_data::FAMILY,
                    0x0042_fa40,
                    extra_data::arrays::navmesh_ptr_drop(e, start_holder)
                );
                return false;
            }
            if e.call(HOLDERS_DIFFER, &args![next_holder, holder]).bool() {
                let triangle = e.mem.u16(next_triangle);
                let edge_value = e.mem.u32(next_edge);
                let navmesh = holder_mesh(e, next_holder);
                let vertices = at(-0x84);
                typed_call!(
                    FAMILY,
                    0x0068_f040,
                    super::navmesh::edge_vertices(
                        e,
                        Ptr::<NavMesh>::new(navmesh),
                        Ptr::new(vertices),
                        triangle,
                        edge_value as i32
                    )
                );
                let first = e.mem.u32(vertices);
                let first_y = e.mem.f32(first + 4);
                let first_x = e.mem.f32(first);
                e.call(0x0045_2dc0, &args![at(-0x7c), first_x, first_y]);
                let second = e.mem.u32(vertices + 4);
                let second_y = e.mem.f32(second + 4);
                let second_x = e.mem.f32(second);
                e.call(0x0045_2dc0, &args![at(-0x74), second_x, second_y]);
                let closest = typed_call!(
                    FAMILY,
                    0x006b_a3d0,
                    super::navmeshmath::segment_line_2d(
                        e,
                        Ptr::<Point2>::new(at(-0xb0)),
                        Ptr::<NiPoint3>::new(at(-0x7c)),
                        Ptr::<NiPoint3>::new(at(-0x74)),
                        Ptr::<NiPoint3>::new(hit),
                        Ptr::<NiPoint3>::new(end_2d)
                    )
                )
                .addr();
                let closest_x = e.mem.u32(closest);
                let closest_y = e.mem.u32(closest + 4);
                e.mem.set_u32(hit, closest_x);
                e.mem.set_u32(hit + 4, closest_y);
            }
            let next_triangle_value = e.mem.u16(next_triangle);
            e.mem.set_u16(current_triangle, next_triangle_value);
            typed_call!(
                extra_data::FAMILY,
                0x0042_f4c0,
                extra_data::arrays::element_assign(e, holder, next_holder)
            );
            let new_hit = at(-0x6c);
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, new_hit));
            let triangle = e.mem.u16(next_triangle);
            let edge_value = e.mem.u32(next_edge);
            let navmesh = holder_mesh(e, next_holder);
            edge = typed_call!(
                FAMILY,
                0x0069_8060,
                super::navmesh::triangle_edge(
                    e,
                    Ptr::<NavMesh>::new(navmesh),
                    triangle,
                    edge_value as i32,
                    Ptr::<Point2>::new(hit),
                    Ptr::<Point2>::new(end_2d),
                    Ptr::<Point2>::new(new_hit)
                )
            );
            let new_x = e.mem.u32(new_hit);
            let new_y = e.mem.u32(new_hit + 4);
            e.mem.set_u32(hit, new_x);
            e.mem.set_u32(hit + 4, new_y);
            typed_call!(
                extra_data::FAMILY,
                0x0042_fa40,
                extra_data::arrays::navmesh_ptr_drop(e, next_holder)
            );
        }

        let reached = if target_navmesh == 0 || (target_triangle & 0xffff) == 0xffff {
            if result.addr() != 0 {
                let navmesh = holder_mesh(e, holder);
                let info = typed_call!(
                    FAMILY,
                    0x0068_efb0,
                    super::navmesh::info(e, Ptr::<NavMesh>::new(navmesh))
                );
                e.call(LOCATION_SET_NAVMESH_INFO, &args![result, info]);
                let triangle = e.mem.u16(current_triangle) as u32;
                e.call(LOCATION_SET_TRIANGLE, &args![result, triangle]);
                e.call(LOCATION_SET_POSITION, &args![result, end]);
            }
            true
        } else if holder_mesh(e, holder) == target_navmesh
            && e.mem.u16(current_triangle) as u32 == (target_triangle & 0xffff)
        {
            if result.addr() != 0 {
                let info = typed_call!(
                    FAMILY,
                    0x0068_efb0,
                    super::navmesh::info(e, Ptr::<NavMesh>::new(target_navmesh))
                );
                let place = at(-0xf4);
                let built = e
                    .call(
                        LOCATION_CONSTRUCT_FROM_MESH_POINT,
                        &args![place, end, info, target_triangle & 0xffff],
                    )
                    .u32();
                typed_call!(
                    FAMILY,
                    0x006d_cce0,
                    super::location::assign(e, result.cast(), Ptr::<PathingLocation>::new(built))
                );
                e.call(LOCATION_DESTRUCT, &args![place]);
            }
            true
        } else {
            false
        };
        typed_call!(
            extra_data::FAMILY,
            0x0042_fa40,
            extra_data::arrays::navmesh_ptr_drop(e, holder)
        );
        typed_call!(
            extra_data::FAMILY,
            0x0042_fa40,
            extra_data::arrays::navmesh_ptr_drop(e, start_holder)
        );
        reached
    })
}
