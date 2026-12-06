//! The small helpers of `pathfind`: a LOS map's navmesh slot and score entry, the navmesh
//! collection wrappers, the box overlap test, the line-of-sight wrapper and a point copy.

use super::copy_point;
use super::layout::PathingLOSMap;
use crate::culling::layout::NiPoint3;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

// Typed from 006d89b0
/// The address of navmesh slot `index` of a `PathingLOSMap`'s `NavMeshes` (+0x1c), through
/// `00877a30`.
pub fn navmesh_slot(e: &mut Engine, this: Ptr<PathingLOSMap>, index: u32) -> Ptr {
    Ptr::new(typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, this.at(PathingLOSMap::navmeshes), index)
    ))
}

// Typed from 006d89d0
/// Fills an 8-byte score entry: the triangle score index at +0 and the score byte at +4. Answers
/// `this`.
pub fn fill_score_entry(e: &mut Engine, this: Ptr, index: u32, score: u8) -> Ptr {
    e.mem.set_u32(this.addr(), index);
    e.mem.set_u8(this.addr() + 4, score);
    this
}

// Typed from 006d8a00
/// `006d8a40` with `single_navmesh` false: collects the navmeshes within `radius` of `location`.
pub fn collect_navmeshes(e: &mut Engine, location: Ptr, radius: f32, list: Ptr) -> bool {
    e.call(0x006d_8a40, &args![location, radius, list, false])
        .bool()
}

// Typed from 006d8a20
/// `006d8a40` with `single_navmesh` true: collects only the navmesh of `location`.
pub fn collect_own_navmesh(e: &mut Engine, location: Ptr, radius: f32, list: Ptr) -> bool {
    e.call(0x006d_8a40, &args![location, radius, list, true])
        .bool()
}

// Typed from 006d93d0
/// Whether the box `a .. b` overlaps the box `c .. d`: `b > c` and `a < d` on every axis. A
/// comparison with a NaN counts as passing.
pub fn boxes_overlap(
    e: &mut Engine,
    a: Ptr<NiPoint3>,
    b: Ptr<NiPoint3>,
    c: Ptr<NiPoint3>,
    d: Ptr<NiPoint3>,
) -> bool {
    for axis in [NiPoint3::x, NiPoint3::y, NiPoint3::z] {
        let (a, b, c, d) = (
            e.get(a, axis),
            e.get(b, axis),
            e.get(c, axis),
            e.get(d, axis),
        );
        if b <= c || a >= d {
            return false;
        }
    }
    true
}

// Typed from 006d7490
/// `Pathing::CheckLineOfSight_ov2`: `006d74c0` with no target navmesh and triangle 0xffff.
pub fn check_line_of_sight(e: &mut Engine, from: Ptr, to: Ptr, result: Ptr, filter: Ptr) -> bool {
    e.call(
        0x006d_74c0,
        &args![from, to, 0u32, 0xffffu32, result, filter],
    )
    .bool()
}

// Typed from 006dad40
/// Copies the three words at `point` into the vector at +0xb0 of `this`.
pub fn copy_point_to_b0(e: &mut Engine, this: Ptr, point: Ptr<NiPoint3>) {
    copy_point(e, point, Ptr::new(this.addr() + 0xb0));
}
