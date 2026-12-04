//! The navmesh search's straight-line point helpers (the `navmeshsearchslpoint` unit of
//! `fallout shared/pathfinding`): the `NavMeshSearchSLPoint` destructor body and its scalar
//! deleting destructor, the two runs that take the request and start the search, the
//! straight-line point test between two points, and `IsGoalNode` over a node's triangle.
//!
//! The floats keep the exe's x87 chains exactly as the translation models them (each step an
//! [`engine_core::x87`] helper, the comparisons against the exe's doubles at unstored
//! precision), as the quantizer of [`super::navsearch`] does: both threads' control words are
//! answered the same way, and the tests run under both.

use super::layout::{NavMesh, NavMeshInfo, NavMeshTriangle, PathingLocation, SearchLocation};
use super::{location, max_cost, navmesh, navsearch, pathfind_accessors, point, search, FAMILY};
use crate::crt;
use crate::culling::layout::NiPoint3;
use crate::dispatch;
use crate::extra_data;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// `operator delete` (`00401030`, cdecl, one word).
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// The vtable of `NavMeshSearchSLPoint` (`0106b96c`, stored by its destructor).
const SL_POINT_VTABLE: u32 = 0x0106_b96c;
/// `004ff7e0`: the `PathingLocation` destructor body.
const LOCATION_DTOR: u32 = 0x004f_f7e0;
/// `006a6b00` (navmeshsearch unit): the `NavMeshSearch` destructor body.
const SEARCH_DTOR: u32 = 0x006a_6b00;
/// `006a6b70` (navmeshsearch unit; `RET 0x18`): `NavMeshSearch`'s search run.
const SEARCH_RUN: u32 = 0x006a_6b70;
/// `006abde0`, `006abc50`: the link and node scrap arrays' destructor bodies.
const LINK_SCRAP_DTOR: u32 = 0x006a_bde0;
/// `009b0bd0`, `006d2c40`, `006d2c20`: three floats of the request (ST0).
const REQUEST_BASE: u32 = 0x009b_0bd0;
/// `004578c0` (`RET 4`): subtracts a 3D vector from `this`.
const POINT3_SUBTRACT: u32 = 0x0045_78c0;
/// `0053d1a0`: `NiPoint3::UnitCross` (`RET 8`: out, other).
const UNIT_CROSS: u32 = 0x0053_d1a0;
/// The vector (`011a9484`) the segment is crossed with.
const UP: u32 = 0x011a_9484;
/// `006dd0d0` (`RET 8`: position, location): a `PathingLocation` constructor from a position and
/// another location.
const LOCATION_FROM: u32 = 0x006d_d0d0;
/// `006d7350` (cdecl, four words): whether the straight line between two locations is clear (AL).
const STRAIGHT_LINE: u32 = 0x006d_7350;
/// `005c3420` (`RET 4`: out): a location's position into `out`; returns `out`.
const LOCATION_POSITION: u32 = 0x005c_3420;
/// `00697440` (`RET 8`: triangle, out): a point of a triangle for the search into `out`.
const TRIANGLE_POINT: u32 = 0x0069_7440;
/// `0068f160` (`RET 0x10`: triangle, three outs): the addresses of a triangle's three vertex
/// positions.
const TRIANGLE_VERTICES: u32 = 0x0068_f160;
/// `00457910`: `NiPoint3::UnitizeGetLength` (ST0).
const UNITIZE_GET_LENGTH: u32 = 0x0045_7910;
/// `004e4450` (cdecl, a float; ST0): rounds up.
const ROUND_UP: u32 = 0x004e_4450;
/// `00697730` (`RET 0x14`: triangle, point, height out, two floats): the height of a point over
/// a triangle (AL).
const TRIANGLE_HEIGHT: u32 = 0x0069_7730;
/// `004e7560`: a 2D vector's length (ST0).
const POINT2_LENGTH: u32 = 0x004e_7560;
/// The `double` under which the segment counts as too short (`01032980`) and the `double` then
/// added to its start's x (`01020758`).
const MIN_LENGTH: u32 = 0x0103_2980;
const LENGTH_NUDGE: u32 = 0x0102_0758;
/// `0.0` (double, `01012060`).
const ZERO: u32 = 0x0101_2060;
/// The `double` (`01011588`) the first step along the segment is scaled by.
const HALF_STEP: u32 = 0x0101_1588;
/// The float (`0106b158`) `00697730` gets twice.
const HEIGHT_TOLERANCE: u32 = 0x0106_b158;

/// `NavMeshSearchSLPoint` fields (PC offsets; the PC layout leaves out the Xbox's debug arrays,
/// so these are named by their use): the target location (+0x20A4, a `PathingLocation`), the
/// found point (+0x20CC), the side direction (+0x20D8), the test start point (+0x20E4) and the
/// request's floats `006ac220` keeps: +0x20F8 from `009b0bd0`, +0x20F4 and +0x20F0 its sums with
/// `006d2c40`'s and `006d2c20`'s (the far and near distances of `006ac3f0`'s test), and +0x20FC
/// from `0069ef80` (the width the side tests shift by).
const TARGET_LOCATION: u32 = 0x20a4;
const FOUND_POINT: u32 = 0x20cc;
const SIDE: u32 = 0x20d8;
const TEST_START: u32 = 0x20e4;
const NEAR_DISTANCE: u32 = 0x20f0;
const FAR_DISTANCE: u32 = 0x20f4;
const BASE_DISTANCE: u32 = 0x20f8;
const WIDTH: u32 = 0x20fc;

/// Copies a point's three floats as words (`MOV`, never through the x87 stack).
#[inline(always)]
fn copy_words(e: &mut Engine, to: u32, from: u32) {
    for i in 0..3u32 {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}

/// The shared set-up of `006ac220` and `006ac340`: the target location from the request's goal
/// (`006dcce0`), and the request's floats: +0x20F8 from `009b0bd0`, +0x20F4 its sum with
/// `006d2c40`'s, +0x20F0 its sum with `006d2c20`'s, +0x20FC from `0069ef80`.
fn take_request(e: &mut Engine, this: u32, request: u32) {
    let goal = typed_call!(FAMILY, 0x006a_9540, search::at_34(e, Ptr::new(request)));
    typed_call!(
        FAMILY,
        0x006d_cce0,
        location::assign(
            e,
            Ptr::<PathingLocation>::new(this + TARGET_LOCATION),
            Ptr::<PathingLocation>::new(goal)
        )
    );
    let base_range = e.call(REQUEST_BASE, &args![request]).f64();
    e.mem.set_u32(this + BASE_DISTANCE, x87_store32(base_range));
    let outer = f64::from(typed_call!(
        FAMILY,
        0x006d_2c40,
        pathfind_accessors::max_distance(e, Ptr::new(request))
    ));
    let base_range = e.call(REQUEST_BASE, &args![request]).f64();
    e.mem
        .set_u32(this + FAR_DISTANCE, x87_store32(x87_add(base_range, outer)));
    let inner = f64::from(typed_call!(
        FAMILY,
        0x006d_2c20,
        pathfind_accessors::min_distance(e, Ptr::new(request))
    ));
    let base_range = e.call(REQUEST_BASE, &args![request]).f64();
    e.mem.set_u32(
        this + NEAR_DISTANCE,
        x87_store32(x87_add(base_range, inner)),
    );
    let radius = typed_call!(
        FAMILY,
        0x0069_ef80,
        search::request_radius(e, Ptr::new(request))
    );
    e.mem.set_u32(this + WIDTH, x87_store32(radius));
}

/// Destroys the locations `006ac8b0` has made, in the order given.
fn destroy_locations(e: &mut Engine, locations: &[u32]) {
    for location in locations {
        e.call(LOCATION_DTOR, &args![*location]);
    }
}

/// Releases the holder `006ac8b0` keeps (extra-data family, by address in the tests that do not
/// name that family).
#[inline(always)]
fn holder_drop(e: &mut Engine, holder: u32) {
    typed_call!(
        extra_data::FAMILY,
        0x0042_fa40,
        extra_data::arrays::navmesh_ptr_drop(e, holder)
    );
}

// Typed from 006ac1b0
/// The destructor body of `NavMeshSearchSLPoint` (by the vtable it stores): the target location
/// (+0x20A4, `004ff7e0`), then the `NavMeshSearch` base (`006a6b00`).
pub fn sl_point_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), SL_POINT_VTABLE);
    e.call(LOCATION_DTOR, &args![this.addr() + TARGET_LOCATION]);
    e.call(SEARCH_DTOR, &args![this]);
}

// Typed from 006ac180
/// `NavMeshSearchSLPoint::scalar deleting destructor` (Xbox PDB): `006ac1b0`, then
/// `operator delete` when bit 0 of `flags` is set.
pub fn sl_point_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006a_c1b0, sl_point_dtor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006ac220
/// Unnamed in the engine map (`RET 0xC`: the request, two words): takes the request (as `006ac340`)
/// and runs the search (`006a6b70(request, first, second, nodes, links, 0)`) with local node and
/// link scrap arrays (`006ad1b0`, `006ad250` with a reserve of 0x20). Returns its result.
pub fn sl_point_run(e: &mut Engine, this: Ptr, request: u32, first: u32, second: u32) -> bool {
    let base = this.addr();
    take_request(e, base, request);
    e.with_stack(0x28, |e, locals| {
        let nodes = locals.addr();
        let links = locals.addr() + 0x14;
        typed_call!(
            FAMILY,
            0x006a_d1b0,
            navsearch::node_scrap_array_new(e, Ptr::new(nodes), 0x20, 0, 0)
        );
        typed_call!(
            FAMILY,
            0x006a_d250,
            navsearch::link_scrap_array_new(e, Ptr::new(links), 0x20, 0, 0)
        );
        let found = e
            .call(
                SEARCH_RUN,
                &args![this, request, first, second, nodes, links, 0u32],
            )
            .u8();
        e.call(LINK_SCRAP_DTOR, &args![links]);
        typed_call!(
            FAMILY,
            0x006a_bc50,
            max_cost::scrap_array_dtor(e, Ptr::new(nodes))
        );
        found != 0
    })
}

// Typed from 006ac340
/// Unnamed in the engine map (`RET 0x14`: the request, four words): takes the request (target
/// location and floats) and returns what `006a6b70(request, a, b, c, d, 0)` returns (EAX).
pub fn sl_point_run_word(
    e: &mut Engine,
    this: Ptr,
    request: u32,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
) -> u32 {
    take_request(e, this.addr(), request);
    e.call(SEARCH_RUN, &args![this, request, a, b, c, d, 0u32])
        .u32()
}

// Typed from 006ac8b0
/// Unnamed in the engine map (`RET 0x10`: from, to, the navmesh, out): tests a straight-line
/// point between `from` and `to`. The segment (nudged in x by the double at `01020758` when
/// shorter than the one at `01032980`) gives the test point at the inner range (+0x20F4) and the
/// test start at the outer range plus the radius from `to`; the side direction (+0x20D8) is the
/// unit cross with `011a9484`. The straight lines (`006d7350`) between the test start's and `to`'s
/// locations, and both shifted by the radius to either side, must be clear, and the test point's
/// location must give a navmesh and triangle (`006dd640`); otherwise false. Below the test point
/// (`00697730` height negative) and with `to` above the test start, the point moves horizontally
/// by what the range circle leaves (false when the circles do not meet). The point is raised by
/// the height and written to `out`. Every made location is destroyed (`004ff7e0`) on each exit.
#[allow(clippy::too_many_lines)]
pub fn sl_point_test(
    e: &mut Engine,
    this: Ptr,
    from: Ptr,
    to: Ptr,
    navmesh: u32,
    out: Ptr,
) -> bool {
    let base = this.addr();
    // 0x210 for the frame, 8, and the four argument words.
    e.with_stack(0x228, |e, block| {
        let ebp = block.addr() + 0x210;
        let from = from.addr();
        let to = to.addr();
        let segment = ebp - 0x44;
        copy_words(e, segment, from);
        e.call(POINT3_SUBTRACT, &args![segment, to]);
        let length = f64::from(typed_call!(
            FAMILY,
            0x0045_7990,
            point::length(e, Ptr::<NiPoint3>::new(segment))
        ));
        e.mem.set_u32(ebp - 0x10, x87_store32(length));
        let min_length: f64 = e.global(MIN_LENGTH);
        if x87_load32(e.mem.u32(ebp - 0x10)) < min_length {
            copy_words(e, segment, from);
            let nudge: f64 = e.global(LENGTH_NUDGE);
            let x = x87_add(x87_load32(e.mem.u32(segment)), nudge);
            e.mem.set_u32(segment, x87_store32(x));
            e.call(POINT3_SUBTRACT, &args![segment, to]);
            let length = f64::from(typed_call!(
                FAMILY,
                0x0045_7990,
                point::length(e, Ptr::<NiPoint3>::new(segment))
            ));
            e.mem.set_u32(ebp - 0x10, x87_store32(length));
        }
        let length_bits = e.mem.u32(ebp - 0x10);
        let inner = x87_div(
            x87_load32(e.mem.u32(base + FAR_DISTANCE)),
            x87_m32(length_bits),
        );
        e.mem.set_u32(ebp - 0x8c, x87_store32(inner));
        let outer = x87_add(
            x87_load32(e.mem.u32(base + FAR_DISTANCE)),
            x87_m32(e.mem.u32(base + WIDTH)),
        );
        let outer = x87_div(outer, x87_m32(length_bits));
        e.mem.set_u32(ebp - 0x70, x87_store32(outer));
        let point = ebp - 0xe8;
        let scale = x87_quiet_bits(e.mem.u32(ebp - 0x8c));
        typed_call!(
            dispatch::FAMILY,
            0x0045_bb20,
            dispatch::math::times(
                e,
                Ptr::<NiPoint3>::new(segment),
                Ptr::<NiPoint3>::new(point),
                f32::from_bits(scale)
            )
        );
        let scale = x87_quiet_bits(e.mem.u32(ebp - 0x70));
        let start = typed_call!(
            dispatch::FAMILY,
            0x0045_bb20,
            dispatch::math::times(
                e,
                Ptr::<NiPoint3>::new(segment),
                Ptr::<NiPoint3>::new(ebp - 0x1bc),
                f32::from_bits(scale)
            )
        )
        .addr();
        copy_words(e, base + TEST_START, start);
        let target = ebp - 0x7c;
        copy_words(e, target, to);
        typed_call!(
            FAMILY,
            0x0063_c8a0,
            point::add_to(e, Ptr::<NiPoint3>::new(point), Ptr::<NiPoint3>::new(to))
        );
        typed_call!(
            FAMILY,
            0x0063_c8a0,
            point::add_to(
                e,
                Ptr::<NiPoint3>::new(base + TEST_START),
                Ptr::<NiPoint3>::new(to)
            )
        );
        let side = e.call(UNIT_CROSS, &args![segment, ebp - 0x1c8, UP]).u32();
        copy_words(e, base + SIDE, side);
        let offset = ebp - 0x88;
        let radius = x87_quiet_bits(e.mem.u32(base + WIDTH));
        typed_call!(
            dispatch::FAMILY,
            0x0045_bb20,
            dispatch::math::times(
                e,
                Ptr::<NiPoint3>::new(base + SIDE),
                Ptr::<NiPoint3>::new(offset),
                f32::from_bits(radius)
            )
        );

        let info = typed_call!(
            FAMILY,
            0x0068_efb0,
            navmesh::info(e, Ptr::<NavMesh>::new(navmesh))
        );
        let start_location = ebp - 0x38;
        typed_call!(
            FAMILY,
            0x006d_cf20,
            location::new_in(
                e,
                Ptr::<PathingLocation>::new(start_location),
                Ptr::<NiPoint3>::new(base + TEST_START),
                Ptr::<NavMeshInfo>::new(info)
            )
        );
        let target_location = ebp - 0x138;
        typed_call!(
            FAMILY,
            0x006d_d0d0,
            location::new_from_location(
                e,
                Ptr::<PathingLocation>::new(target_location),
                target,
                Ptr::<PathingLocation>::new(base + TARGET_LOCATION)
            )
        );
        let clear = e
            .call(
                STRAIGHT_LINE,
                &args![start_location, target_location, 0u32, 0u32],
            )
            .u8();
        if clear == 0 {
            destroy_locations(e, &[target_location, start_location]);
            return false;
        }
        let left_start = ebp - 0x110;
        let shifted = typed_call!(
            FAMILY,
            0x0043_9ef0,
            point::subtract(
                e,
                Ptr::<NiPoint3>::new(base + TEST_START),
                Ptr::<NiPoint3>::new(ebp - 0x1d8),
                Ptr::<NiPoint3>::new(offset)
            )
        )
        .addr();
        typed_call!(
            FAMILY,
            0x006d_d0d0,
            location::new_from_location(
                e,
                Ptr::<PathingLocation>::new(left_start),
                shifted,
                Ptr::<PathingLocation>::new(start_location)
            )
        );
        let left_target = ebp - 0x6c;
        let shifted = typed_call!(
            FAMILY,
            0x0043_9ef0,
            point::subtract(
                e,
                Ptr::<NiPoint3>::new(target),
                Ptr::<NiPoint3>::new(ebp - 0x1e4),
                Ptr::<NiPoint3>::new(offset)
            )
        )
        .addr();
        typed_call!(
            FAMILY,
            0x006d_d0d0,
            location::new_from_location(
                e,
                Ptr::<PathingLocation>::new(left_target),
                shifted,
                Ptr::<PathingLocation>::new(target_location)
            )
        );
        let clear = e
            .call(STRAIGHT_LINE, &args![left_start, left_target, 0u32, 0u32])
            .u8();
        if clear == 0 {
            destroy_locations(
                e,
                &[left_target, left_start, target_location, start_location],
            );
            return false;
        }
        let right_start = ebp - 0xb4;
        let shifted = typed_call!(
            FAMILY,
            0x0043_9e90,
            point::add(
                e,
                Ptr::<NiPoint3>::new(base + TEST_START),
                Ptr::<NiPoint3>::new(ebp - 0x1f4),
                Ptr::<NiPoint3>::new(offset)
            )
        )
        .addr();
        typed_call!(
            FAMILY,
            0x006d_d0d0,
            location::new_from_location(
                e,
                Ptr::<PathingLocation>::new(right_start),
                shifted,
                Ptr::<PathingLocation>::new(start_location)
            )
        );
        let right_target = ebp - 0xdc;
        let shifted = typed_call!(
            FAMILY,
            0x0043_9e90,
            point::add(
                e,
                Ptr::<NiPoint3>::new(target),
                Ptr::<NiPoint3>::new(ebp - 0x200),
                Ptr::<NiPoint3>::new(offset)
            )
        )
        .addr();
        typed_call!(
            FAMILY,
            0x006d_d0d0,
            location::new_from_location(
                e,
                Ptr::<PathingLocation>::new(right_target),
                shifted,
                Ptr::<PathingLocation>::new(target_location)
            )
        );
        let clear = e
            .call(STRAIGHT_LINE, &args![right_start, right_target, 0u32, 0u32])
            .u8();
        if clear == 0 {
            destroy_locations(
                e,
                &[
                    right_target,
                    right_start,
                    left_target,
                    left_start,
                    target_location,
                    start_location,
                ],
            );
            return false;
        }
        let point_location = ebp - 0x160;
        typed_call!(
            FAMILY,
            0x006d_d0d0,
            location::new_from_location(
                e,
                Ptr::<PathingLocation>::new(point_location),
                point,
                Ptr::<PathingLocation>::new(start_location)
            )
        );
        let holder = ebp - 0x168;
        typed_call!(
            extra_data::FAMILY,
            0x0042_fb00,
            extra_data::arrays::navmesh_ptr_null(e, holder)
        );
        let all = [
            point_location,
            right_target,
            right_start,
            left_target,
            left_start,
            target_location,
            start_location,
        ];
        let found = u8::from(typed_call!(
            FAMILY,
            0x006d_d640,
            location::mesh_and_triangle(
                e,
                Ptr::<PathingLocation>::new(point_location),
                Ptr::new(holder),
                Ptr::new(ebp - 0x170)
            )
        ));
        e.mem.set_u8(ebp - 0x169, found);
        if e.mem.u8(ebp - 0x169) == 0 {
            holder_drop(e, holder);
            destroy_locations(e, &all);
            return false;
        }
        let tolerance = x87_quiet_bits(e.global::<u32>(HEIGHT_TOLERANCE));
        let tolerance_again = x87_quiet_bits(e.global::<u32>(HEIGHT_TOLERANCE));
        let triangle_navmesh = Ptr::<NavMesh>::new(typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, holder)
        ));
        let height = ebp - 0x164;
        let over = typed_call!(
            FAMILY,
            0x0069_7730,
            navmesh_util_query::fn_00697730(
                e,
                triangle_navmesh,
                e.mem.u16(ebp - 0x170),
                Ptr::new(point),
                Ptr::new(height),
                f32::from_bits(tolerance),
                f32::from_bits(tolerance_again)
            )
        );
        e.mem.set_u8(ebp - 0x171, u8::from(over));
        let zero: f64 = e.global(ZERO);
        if x87_load32(e.mem.u32(height)) < zero {
            let above = x87_sub(
                x87_load32(e.mem.u32(target + 8)),
                x87_m32(e.mem.u32(base + TEST_START + 8)),
            );
            if above > zero {
                let rest = ebp - 0x180;
                copy_words(e, rest, to);
                e.call(POINT3_SUBTRACT, &args![rest, point]);
                let distance = f64::from(typed_call!(
                    FAMILY,
                    0x0045_7990,
                    point::length(e, Ptr::<NiPoint3>::new(rest))
                ));
                e.mem.set_u32(ebp - 0x184, x87_store32(distance));
                let left = x87_sub(
                    x87_load32(e.mem.u32(ebp - 0x184)),
                    x87_m32(e.mem.u32(base + BASE_DISTANCE)),
                );
                let left = x87_sub(left, x87_m32(e.mem.u32(base + WIDTH)));
                e.mem.set_u32(ebp - 0x18c, x87_store32(left));
                let fraction = x87_div(
                    x87_load32(e.mem.u32(ebp - 0x18c)),
                    x87_m32(e.mem.u32(ebp - 0x184)),
                );
                e.mem.set_u32(ebp - 0x210, x87_store32(fraction));
                let fraction = x87_quiet_bits(e.mem.u32(ebp - 0x210));
                typed_call!(
                    FAMILY,
                    0x0043_9180,
                    point::scale_by(e, Ptr::<NiPoint3>::new(rest), f32::from_bits(fraction))
                );
                typed_call!(
                    FAMILY,
                    0x0043_9e90,
                    point::add(
                        e,
                        Ptr::<NiPoint3>::new(point),
                        Ptr::<NiPoint3>::new(ebp - 0x1b0),
                        Ptr::<NiPoint3>::new(rest)
                    )
                );
                let flat = ebp - 0x19c;
                let x = x87_quiet_bits(e.mem.u32(rest));
                let y = x87_quiet_bits(e.mem.u32(rest + 4));
                typed_call!(
                    dispatch::FAMILY,
                    0x0045_2dc0,
                    dispatch::math::point2_new(
                        e,
                        Ptr::new(flat),
                        f32::from_bits(x),
                        f32::from_bits(y)
                    )
                );
                let flat_length = e.call(POINT2_LENGTH, &args![flat]).f64();
                e.mem.set_u32(ebp - 0x190, x87_store32(flat_length));
                let squared = x87_mul(
                    x87_load32(e.mem.u32(ebp - 0x18c)),
                    x87_m32(e.mem.u32(ebp - 0x18c)),
                );
                e.mem.set_u32(ebp - 0x1a0, x87_store32(squared));
                let rise = x87_add(x87_load32(e.mem.u32(point + 8)), x87_m32(e.mem.u32(height)));
                let rise = x87_sub(x87_m32(e.mem.u32(ebp - 0x1a8)), rise);
                e.mem.set_u32(ebp - 0x1a4, x87_store32(rise));
                let rise = x87_mul(
                    x87_load32(e.mem.u32(ebp - 0x1a4)),
                    x87_m32(e.mem.u32(ebp - 0x1a4)),
                );
                e.mem.set_u32(ebp - 0x1a4, x87_store32(rise));
                if x87_load32(e.mem.u32(ebp - 0x1a0)) < x87_load32(e.mem.u32(ebp - 0x1a4)) {
                    holder_drop(e, holder);
                    destroy_locations(e, &all);
                    return false;
                }
                let across = x87_sub(
                    x87_load32(e.mem.u32(ebp - 0x1a0)),
                    x87_m32(e.mem.u32(ebp - 0x1a4)),
                );
                e.mem.set_u32(ebp - 0x188, x87_store32(across));
                let across = x87_quiet_bits(e.mem.u32(ebp - 0x188));
                let root = f64::from(typed_call!(
                    FAMILY,
                    0x0045_79e0,
                    point::root_of(e, f32::from_bits(across))
                ));
                e.mem.set_u32(ebp - 0x188, x87_store32(root));
                let flat_length = x87_load32(e.mem.u32(ebp - 0x190));
                let root = x87_load32(e.mem.u32(ebp - 0x188));
                if flat_length <= root {
                    holder_drop(e, holder);
                    destroy_locations(e, &all);
                    return false;
                }
                let shift = x87_sub(
                    x87_load32(e.mem.u32(ebp - 0x190)),
                    x87_m32(e.mem.u32(ebp - 0x188)),
                );
                e.mem.set_u32(ebp - 0x194, x87_store32(shift));
                let shift = x87_quiet_bits(e.mem.u32(ebp - 0x194));
                typed_call!(
                    FAMILY,
                    0x006a_d180,
                    navsearch::scale_point_2d(e, Ptr::new(flat), f32::from_bits(shift))
                );
                let x = x87_add(x87_load32(e.mem.u32(point)), x87_m32(e.mem.u32(flat)));
                e.mem.set_u32(point, x87_store32(x));
                let y = x87_add(
                    x87_load32(e.mem.u32(point + 4)),
                    x87_m32(e.mem.u32(flat + 4)),
                );
                e.mem.set_u32(point + 4, x87_store32(y));
            }
        }
        let z = x87_add(x87_load32(e.mem.u32(point + 8)), x87_m32(e.mem.u32(height)));
        e.mem.set_u32(point + 8, x87_store32(z));
        copy_words(e, out.addr(), point);
        holder_drop(e, holder);
        destroy_locations(e, &all);
        true
    })
}

#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-aware as the exe: an unordered comparison takes its branch.
// Typed from 006ac3f0
/// `NavMeshSearchSLPoint::IsGoalNode` (Xbox PDB; `RET 4`): whether a point on the node's triangle
/// has a clear straight line to the target. The target's horizontal distance to the triangle's
/// point (`00697440`) must be within the outer range plus the distance from the triangle's first
/// vertex (squared, ordered), and not inside the inner range (when that is positive). The node's
/// center is tried first (`006ac8b0`); then, when the vertex is farther than the radius, points
/// along the triangle's extent across the side direction (its vertices' extreme dot products,
/// `00457910` for the length, `004e4450` for the count) at half-step offsets. A clear point is
/// kept at +0x20CC.
pub fn sl_point_is_goal(e: &mut Engine, this: Ptr, node: Ptr) -> bool {
    let base = this.addr();
    e.with_stack(0x100, |e, locals| {
        let ebp = locals.addr() + 0x100;
        let navmesh = e.mem.u32(node.addr() + 8);
        e.mem.set_u32(ebp - 8, navmesh);
        let triangle = e.mem.u16(node.addr() + 0xc);
        e.mem.set_u16(ebp - 4, triangle);
        let target = ebp - 0x30;
        e.call(LOCATION_POSITION, &args![base + TARGET_LOCATION, target]);
        let offset = ebp - 0x48;
        copy_words(e, offset, target);
        let near = ebp - 0x3c;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, near));
        typed_call!(
            FAMILY,
            0x0069_7440,
            navmesh_util_query::fn_00697440(
                e,
                Ptr::<NavMesh>::new(e.mem.u32(ebp - 8)),
                e.mem.u16(ebp - 4),
                Ptr::new(near)
            )
        );
        e.call(POINT3_SUBTRACT, &args![offset, near]);
        let horizontal = f64::from(typed_call!(
            FAMILY,
            0x0059_5c80,
            point::length_xy_squared(e, Ptr::<NiPoint3>::new(offset))
        ));
        e.mem.set_u32(ebp - 0x1c, x87_store32(horizontal));
        let record = typed_call!(
            FAMILY,
            0x0055_82f0,
            navmesh::triangle(
                e,
                Ptr::<NavMesh>::new(e.mem.u32(ebp - 8)),
                e.mem.u16(ebp - 4)
            )
        )
        .addr();
        let vertex = typed_call!(
            FAMILY,
            0x0055_82d0,
            navmesh::vertex(e, Ptr::<NavMeshTriangle>::new(record), 0)
        );
        let position = typed_call!(
            FAMILY,
            0x0068_f0a0,
            navmesh::vertex_point(e, Ptr::<NavMesh>::new(e.mem.u32(ebp - 8)), vertex)
        )
        .addr();
        let corner = ebp - 0x14;
        copy_words(e, corner, position);
        e.call(POINT3_SUBTRACT, &args![corner, near]);
        let reach = f64::from(typed_call!(
            FAMILY,
            0x0045_7990,
            point::length(e, Ptr::<NiPoint3>::new(corner))
        ));
        e.mem.set_u32(ebp - 0x24, x87_store32(reach));
        let outer = x87_add(
            x87_load32(e.mem.u32(base + FAR_DISTANCE)),
            x87_m32(e.mem.u32(ebp - 0x24)),
        );
        e.mem.set_u32(ebp - 0x20, x87_store32(outer));
        let squared = x87_mul(
            x87_load32(e.mem.u32(ebp - 0x20)),
            x87_m32(e.mem.u32(ebp - 0x20)),
        );
        e.mem.set_u32(ebp - 0x18, x87_store32(squared));
        let squared = x87_load32(e.mem.u32(ebp - 0x18));
        let distance = x87_load32(e.mem.u32(ebp - 0x1c));
        if !(squared >= distance) {
            return false;
        }
        let inner = x87_sub(
            x87_load32(e.mem.u32(base + NEAR_DISTANCE)),
            x87_m32(e.mem.u32(ebp - 0x24)),
        );
        e.mem.set_u32(ebp - 0x4c, x87_store32(inner));
        let zero: f64 = e.global(ZERO);
        if x87_load32(e.mem.u32(ebp - 0x4c)) > zero {
            let inner_squared = x87_mul(
                x87_load32(e.mem.u32(ebp - 0x4c)),
                x87_m32(e.mem.u32(ebp - 0x4c)),
            );
            if x87_load32(e.mem.u32(ebp - 0x1c)) < inner_squared {
                return false;
            }
        }
        let center = ebp - 0x64;
        typed_call!(
            FAMILY,
            0x006a_6eb0,
            search::location_center(
                e,
                Ptr::<SearchLocation>::new(node.addr() + 8),
                Ptr::<NiPoint3>::new(center)
            )
        );
        let found = ebp - 0x58;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, found));
        if typed_call!(
            FAMILY,
            0x006a_c8b0,
            sl_point_test(
                e,
                this,
                Ptr::new(center),
                Ptr::new(target),
                e.mem.u32(ebp - 8),
                Ptr::new(found)
            )
        ) {
            copy_words(e, base + FOUND_POINT, found);
            return true;
        }
        let radius = x87_load32(e.mem.u32(base + WIDTH));
        if !(radius < x87_load32(e.mem.u32(ebp - 0x24))) {
            return false;
        }
        let vertices = ebp - 0xa0;
        e.call(
            TRIANGLE_VERTICES,
            &args![
                e.mem.u32(ebp - 8),
                u32::from(e.mem.u16(ebp - 4)),
                vertices,
                vertices + 4,
                vertices + 8
            ],
        );
        let relative = ebp - 0x94;
        copy_words(e, relative, e.mem.u32(vertices));
        e.call(POINT3_SUBTRACT, &args![relative, target]);
        let dot = f64::from(typed_call!(
            leaf::FAMILY,
            0x004b_6190,
            leaf::point3_dot(e, relative, base + SIDE)
        ));
        e.mem.set_u32(ebp - 0xc4, x87_store32(dot));
        let low = x87_quiet_bits(e.mem.u32(ebp - 0xc4));
        e.mem.set_u32(ebp - 0x78, low);
        let mut index = 1i32;
        while index < 3 {
            let vertex = e.mem.u32(vertices.wrapping_add((index as u32) * 4));
            copy_words(e, relative, vertex);
            e.call(POINT3_SUBTRACT, &args![relative, target]);
            let dot = f64::from(typed_call!(
                leaf::FAMILY,
                0x004b_6190,
                leaf::point3_dot(e, relative, base + SIDE)
            ));
            e.mem.set_u32(ebp - 0xd4, x87_store32(dot));
            let value = x87_load32(e.mem.u32(ebp - 0xd4));
            if x87_load32(e.mem.u32(ebp - 0xc4)) < value {
                let value = x87_quiet_bits(e.mem.u32(ebp - 0xd4));
                e.mem.set_u32(ebp - 0xc4, value);
            } else if x87_load32(e.mem.u32(ebp - 0x78)) > value {
                let value = x87_quiet_bits(e.mem.u32(ebp - 0xd4));
                e.mem.set_u32(ebp - 0x78, value);
            }
            index = index.wrapping_add(1);
        }
        let low = x87_quiet_bits(e.mem.u32(ebp - 0x78));
        let scaled = typed_call!(
            dispatch::FAMILY,
            0x0045_bb20,
            dispatch::math::times(
                e,
                Ptr::<NiPoint3>::new(base + SIDE),
                Ptr::<NiPoint3>::new(ebp - 0xe4),
                f32::from_bits(low)
            )
        )
        .addr();
        let first = ebp - 0x88;
        typed_call!(
            FAMILY,
            0x0043_9e90,
            point::add(
                e,
                Ptr::<NiPoint3>::new(base + TEST_START),
                Ptr::<NiPoint3>::new(first),
                Ptr::<NiPoint3>::new(scaled)
            )
        );
        let high = x87_quiet_bits(e.mem.u32(ebp - 0xc4));
        let scaled = typed_call!(
            dispatch::FAMILY,
            0x0045_bb20,
            dispatch::math::times(
                e,
                Ptr::<NiPoint3>::new(base + SIDE),
                Ptr::<NiPoint3>::new(ebp - 0xf0),
                f32::from_bits(high)
            )
        )
        .addr();
        typed_call!(
            FAMILY,
            0x0043_9e90,
            point::add(
                e,
                Ptr::<NiPoint3>::new(base + TEST_START),
                Ptr::<NiPoint3>::new(ebp - 0x74),
                Ptr::<NiPoint3>::new(scaled)
            )
        );
        let span = ebp - 0xbc;
        copy_words(e, span, ebp - 0x74);
        e.call(POINT3_SUBTRACT, &args![span, first]);
        let length = e.call(UNITIZE_GET_LENGTH, &args![span]).f64();
        e.mem.set_u32(ebp - 0xcc, x87_store32(length));
        let steps = x87_div(
            x87_load32(e.mem.u32(ebp - 0xcc)),
            x87_m32(e.mem.u32(base + WIDTH)),
        );
        e.mem.set_u32(ebp - 0xb0, x87_store32(steps));
        let steps = x87_quiet_bits(e.mem.u32(ebp - 0xb0));
        let rounded = e.call(ROUND_UP, &args![steps]).f64();
        e.mem.set_u32(ebp - 0xc0, x87_store32(rounded));
        let chopped = typed_call!(
            crt::FAMILY,
            0x00ec_62c0,
            crt::math::ftol2_sse(e, x87_load32(e.mem.u32(ebp - 0xc0)))
        );
        let count = i32::from_ne_bytes(chopped.to_ne_bytes()[..4].try_into().unwrap());
        let step = x87_div(
            x87_load32(e.mem.u32(ebp - 0xcc)),
            x87_m32(e.mem.u32(ebp - 0xc0)),
        );
        e.mem.set_u32(ebp - 0x7c, x87_store32(step));
        let half: f64 = e.global(HALF_STEP);
        let along = x87_mul(x87_load32(e.mem.u32(ebp - 0x7c)), half);
        e.mem.set_u32(ebp - 0x68, x87_store32(along));
        let candidate = ebp - 0xac;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, candidate));
        let mut index = 0i32;
        while index < count {
            let along = x87_quiet_bits(e.mem.u32(ebp - 0x68));
            let offset = typed_call!(
                dispatch::FAMILY,
                0x0045_bb20,
                dispatch::math::times(
                    e,
                    Ptr::<NiPoint3>::new(span),
                    Ptr::<NiPoint3>::new(ebp - 0xfc),
                    f32::from_bits(along)
                )
            )
            .addr();
            copy_words(e, candidate, offset);
            typed_call!(
                FAMILY,
                0x0063_c8a0,
                point::add_to(
                    e,
                    Ptr::<NiPoint3>::new(candidate),
                    Ptr::<NiPoint3>::new(first)
                )
            );
            if typed_call!(
                FAMILY,
                0x006a_c8b0,
                sl_point_test(
                    e,
                    this,
                    Ptr::new(candidate),
                    Ptr::new(target),
                    e.mem.u32(ebp - 8),
                    Ptr::new(found)
                )
            ) {
                copy_words(e, base + FOUND_POINT, found);
                return true;
            }
            let along = x87_add(
                x87_load32(e.mem.u32(ebp - 0x68)),
                x87_m32(e.mem.u32(ebp - 0x7c)),
            );
            e.mem.set_u32(ebp - 0x68, x87_store32(along));
            index = index.wrapping_add(1);
        }
        false
    })
}

use super::navmesh_util_query;
