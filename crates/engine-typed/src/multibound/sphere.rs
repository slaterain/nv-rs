//! `BSMultiBoundSphere`: the multibound sphere shape (`BSMultiBoundShape` plus a centre at +0xc and
//! a radius at +0x18, vtable `0101ea8c`). Its constructor, clone, streaming, comparison, viewer
//! strings and the bound tests the culling code calls on it.
//!
//! **Floats.** These run on the main thread and on the AI threads (the culling walk reaches the
//! bound tests from both), so the family's row is `Threads::Both`: the x87 steps go through
//! [`engine_core::x87`] in the exe's order, and a float the exe copies with `FLD`/`FSTP` is quieted
//! as the x87 load does.

use super::{shape, FAMILY};
use crate::dispatch;
use crate::pathing;
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// `BSMultiBoundSphere` fields (PC offsets) and size.
const CENTER: u32 = 0x0c;
const RADIUS: u32 = 0x18;
const SPHERE_SIZE: u32 = 0x1c;
/// `BSMultiBoundSphere`'s vtable.
const SPHERE_VTABLE: u32 = 0x0101_ea8c;
/// A point's `LoadBinary` (`00a59be0`) and `SaveBinary` (`00a69780`); the stream's float load and
/// save (`00a26df0`, `00a3da50`), cdecl with the float's address.
const POINT_LOAD_BINARY: u32 = 0x00a5_9be0;
const POINT_SAVE_BINARY: u32 = 0x00a6_9780;
const STREAM_LOAD_FLOAT: u32 = 0x00a2_6df0;
const STREAM_SAVE_FLOAT: u32 = 0x00a3_da50;
/// `NiGetViewerString` (`00a7d330`), the word at `01203108` it is given, the float overload
/// (`00a7d550`), a point's (`00a59af0`) and the strings' add (`0096a610`).
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
const TYPE_NAME_WORD: u32 = 0x0120_3108;
const FLOAT_VIEWER_STRING: u32 = 0x00a7_d550;
const POINT_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
const ADD_VIEWER_STRING: u32 = 0x0096_a610;
/// The labels `"Center"` and `"Radius"`.
const CENTER_LABEL: u32 = 0x010c_1040;
const RADIUS_LABEL: u32 = 0x0101_5a9c;
/// `BSMultiBoundOBB::GetVertices` (`00c37a00`) and `NiBound::WhichSide` (`004b6100`).
const OBB_GET_VERTICES: u32 = 0x00c3_7a00;
const BOUND_WHICH_SIDE: u32 = 0x004b_6100;
/// The `double` 0.0 (`01012060`).
const ZERO: u32 = 0x0101_2060;
/// Vtable slots: `QType` and `SetCenter`.
const SLOT_TYPE: u32 = 0x8c;
const SLOT_SET_CENTER: u32 = 0xb8;

/// Copies `count` words (`MOV` copies: no quieting).
fn copy_words(e: &mut Engine, from: u32, to: u32, count: u32) {
    for word in 0..count {
        let value = e.mem.u32(from.wrapping_add(4 * word));
        e.mem.set_u32(to.wrapping_add(4 * word), value);
    }
}

/// Adds `string` to `strings` through a local word holding it, as the exe does.
fn add_viewer_string(e: &mut Engine, strings: Ptr, string: u32) {
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), string);
        e.call(ADD_VIEWER_STRING, &args![strings, local]);
    });
}

// Typed from 00c38000
/// Forwards `this` and the stream to the shared `LinkObject` body (`00c4fa10`).
pub fn link_object_a(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c4_fa10,
        shape::link_object_forward(e, this.cast(), stream)
    );
}

// Typed from 00c4fc50
/// Forwards `this` and the stream to the shared `LinkObject` body (`00c4fa10`).
pub fn link_object_b(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c4_fa10,
        shape::link_object_forward(e, this.cast(), stream)
    );
}

// Typed from 00c4fb10
/// `BSMultiBoundSphere::BSMultiBoundSphere` (the overload the map calls `_ov2`): the
/// `BSMultiBoundShape` constructor, then the class's vtable. Answers `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x00c4_f980, shape::constructor(e, this.cast()));
    e.mem.set_u32(this.addr(), SPHERE_VTABLE);
    this
}

// Typed from 00c38020
/// `BSMultiBoundShape::RegisterStreamables` (`00c4fa30`), its byte normalized to true or false.
pub fn register_streamables_a(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x00c4_fa30,
        shape::register_streamables(e, this.cast(), stream)
    )
}

/// `operator new(0x1c)` and the constructor when the block is not null.
fn new_sphere(e: &mut Engine) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, SPHERE_SIZE)
    );
    if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(FAMILY, 0x00c4_fb10, construct(e, Ptr::new(block)))
    }
}

// Typed from 00c4fb30
/// `BSMultiBoundSphere::CreateClone`: a new sphere, then this sphere's members copied into it
/// (`CopyMembers` runs on a null clone too). Answers the clone.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let clone = new_sphere(e);
    typed_call!(FAMILY, 0x00c4_fbc0, copy_members(e, this, clone, cloning));
    clone
}

// Typed from 00c4fbc0
/// `BSMultiBoundSphere::CopyMembers`: the shape's `CopyMembers`, the clone's `SetCenter` (slot
/// 0xb8) with this sphere's centre, then the radius copied through the x87.
pub fn copy_members(e: &mut Engine, this: Ptr, clone: Ptr, cloning: Ptr) {
    typed_call!(
        FAMILY,
        0x00c4_f9b0,
        shape::copy_members(e, this.cast(), clone.cast(), cloning.addr())
    );
    e.vcall(
        clone.addr(),
        SLOT_SET_CENTER,
        &args![this.addr().wrapping_add(CENTER)],
    );
    let radius = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(RADIUS)));
    e.mem.set_u32(clone.addr().wrapping_add(RADIUS), radius);
}

// Typed from 00c4fc10
/// `BSMultiBoundSphere::LoadBinary`: the shape's part, the centre (a point's `LoadBinary`), then
/// the radius.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c4_f9f0,
        shape::load_binary(e, this.cast(), stream)
    );
    e.call(
        POINT_LOAD_BINARY,
        &args![this.addr().wrapping_add(CENTER), stream],
    );
    e.call(
        STREAM_LOAD_FLOAT,
        &args![stream, this.addr().wrapping_add(RADIUS)],
    );
}

// Typed from 00c4fc70
/// `BSMultiBoundShape::RegisterStreamables` (`00c4fa30`), its byte normalized to true or false.
pub fn register_streamables_b(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x00c4_fa30,
        shape::register_streamables(e, this.cast(), stream)
    )
}

// Typed from 00c4fca0
/// `BSMultiBoundSphere::SaveBinary`: the shape's save body, the centre (a point's `SaveBinary`),
/// then the radius.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c4_fa60,
        shape::save_binary_forward(e, this.cast(), stream)
    );
    e.call(
        POINT_SAVE_BINARY,
        &args![this.addr().wrapping_add(CENTER), stream],
    );
    e.call(
        STREAM_SAVE_FLOAT,
        &args![stream, this.addr().wrapping_add(RADIUS)],
    );
}

// Typed from 00c4fce0
/// `BSMultiBoundSphere::IsEqual`: the shape's `IsEqual`, and when it holds, the centres equal
/// component by component and the radii equal (`FUCOMPP`: a NaN is never equal; this sphere's
/// radius is copied first).
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if typed_call!(
        FAMILY,
        0x00c4_fa80,
        shape::is_equal(e, this.cast(), other.cast())
    ) == 0
    {
        return false;
    }
    let center = (0..3).all(|axis| {
        x87_load32(e.mem.u32(this.addr().wrapping_add(CENTER + 4 * axis)))
            == x87_load32(e.mem.u32(other.addr().wrapping_add(CENTER + 4 * axis)))
    });
    let radius = x87_load32(x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(RADIUS))))
        == x87_load32(e.mem.u32(other.addr().wrapping_add(RADIUS)));
    center && radius
}

// Typed from 00c4fdb0
/// The class's stream creator (no arguments): a new sphere, constructed; null when the allocation
/// fails.
pub fn create(e: &mut Engine) -> Ptr {
    new_sphere(e)
}

// Typed from 00c4fe30
/// `BSMultiBoundSphere::GetViewerStrings`: the shape's strings, the string `NiGetViewerString`
/// makes of the word at `01203108`, the centre's (`"Center"`) and the radius's (`00a7d550` with
/// `"Radius"` and the radius copied through the x87), each added through `0096a610`.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00c4_fab0,
        shape::get_viewer_strings(e, this.cast(), strings)
    );
    let type_name = e.mem.u32(TYPE_NAME_WORD);
    let first = e.call(GET_VIEWER_STRING, &args![type_name]).u32();
    add_viewer_string(e, strings, first);
    let second = e
        .call(
            POINT_GET_VIEWER_STRING,
            &args![this.addr().wrapping_add(CENTER), CENTER_LABEL],
        )
        .u32();
    add_viewer_string(e, strings, second);
    let radius = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(RADIUS)));
    let third = e
        .call(FLOAT_VIEWER_STRING, &args![RADIUS_LABEL, radius])
        .u32();
    add_viewer_string(e, strings, third);
}

// Typed from 00c4fec0
/// Vtable slot 0x8c (`QType`): 3, the type the other shapes' `CheckBound` treat as a bound with a
/// `GetNiBound`.
pub fn q_type(_e: &mut Engine, _this: Ptr) -> u32 {
    3
}

// Typed from 00c4fed0
/// `BSMultiBoundSphere::CheckBound` for a bound sphere (slot 0x98; `sphere` holds the centre and
/// the radius at +0xc): 2 when the centre distance minus (this radius minus the other) is not
/// above zero; else 1 when it minus (this radius plus the other) is not above zero; else 0 (an
/// unordered value is above).
pub fn check_bound(e: &mut Engine, this: Ptr, sphere: Ptr) -> u32 {
    e.with_stack(12, |e, offset| {
        typed_call!(
            pathing::FAMILY,
            0x0043_9ef0,
            pathing::point::subtract(
                e,
                Ptr::new(this.addr().wrapping_add(CENTER)),
                offset.cast(),
                sphere.cast()
            )
        );
        let distance = x87_store32(f64::from(typed_call!(
            pathing::FAMILY,
            0x0045_7990,
            pathing::point::length(e, offset.cast())
        )));
        let zero: f64 = e.global(ZERO);
        let other = x87_quiet_bits(e.mem.u32(sphere.addr().wrapping_add(0xc)));
        let own = x87_load32(e.mem.u32(this.addr().wrapping_add(RADIUS)));
        let reach = x87_sub(own, x87_m32(other));
        if x87_sub(x87_m32(distance), reach) <= zero {
            return 2;
        }
        let other = x87_quiet_bits(e.mem.u32(sphere.addr().wrapping_add(0xc)));
        let own = x87_load32(e.mem.u32(this.addr().wrapping_add(RADIUS)));
        let reach = x87_add(own, x87_m32(other));
        if x87_sub(x87_m32(distance), reach) <= zero {
            1
        } else {
            0
        }
    })
}

/// The vertex test of `CheckBound` for a box: 0 as soon as one of the eight vertices at
/// `vertices` is farther from the centre than the radius (squared distance against the radius
/// squared, both stored as floats; an unordered pair passes), else 2.
fn vertices_within(e: &mut Engine, this: Ptr, vertices: u32) -> u32 {
    let radius = e.mem.u32(this.addr().wrapping_add(RADIUS));
    let radius_squared = x87_store32(x87_mul(
        x87_load32(radius),
        x87_m32(e.mem.u32(this.addr().wrapping_add(RADIUS))),
    ));
    e.with_stack(12, |e, offset| {
        for vertex in 0..8u32 {
            typed_call!(
                pathing::FAMILY,
                0x0043_9ef0,
                pathing::point::subtract(
                    e,
                    Ptr::new(this.addr().wrapping_add(CENTER)),
                    offset.cast(),
                    Ptr::new(vertices.wrapping_add(12 * vertex))
                )
            );
            let squared = x87_store32(f64::from(typed_call!(
                pathing::FAMILY,
                0x004a_7290,
                pathing::point::length_squared(e, offset.cast())
            )));
            if x87_load32(radius_squared) < x87_load32(squared) {
                return 0;
            }
        }
        2
    })
}

// Typed from 00c4ff60
/// `BSMultiBoundSphere::CheckBound` for another bound (slot 0x94; `other` a `BSMultiBound`, its
/// shape at +0xc): by the shape's `QType`. Type 1: the axis-aligned box's eight vertices must all
/// be within the radius: 2, else 0. Type 2: the same for the oriented box. Type 3: the centre
/// distance plus the other sphere's radius minus this one's not above zero gives 2, else 0. Any
/// other type: 0. The shape word is read again in each branch, as the exe does.
pub fn check_bound_other(e: &mut Engine, this: Ptr, other: Ptr) -> u32 {
    let shape = e.mem.u32(other.addr().wrapping_add(0xc));
    match e.vcall(shape, SLOT_TYPE, &[]).u32() {
        kind @ (1 | 2) => {
            let shape = e.mem.u32(other.addr().wrapping_add(0xc));
            e.with_stack(96, |e, vertices| {
                if kind == 1 {
                    typed_call!(
                        dispatch::FAMILY,
                        0x00c3_9270,
                        dispatch::math::box_corners(e, Ptr::new(shape), vertices)
                    );
                } else {
                    e.call(OBB_GET_VERTICES, &args![shape, vertices]);
                }
                vertices_within(e, this, vertices.addr())
            })
        }
        3 => {
            let shape = e.mem.u32(other.addr().wrapping_add(0xc));
            e.with_stack(12, |e, offset| {
                typed_call!(
                    pathing::FAMILY,
                    0x0043_9ef0,
                    pathing::point::subtract(
                        e,
                        Ptr::new(this.addr().wrapping_add(CENTER)),
                        offset.cast(),
                        Ptr::new(shape.wrapping_add(CENTER))
                    )
                );
                let distance = x87_store32(f64::from(typed_call!(
                    pathing::FAMILY,
                    0x0045_7990,
                    pathing::point::length(e, offset.cast())
                )));
                let zero: f64 = e.global(ZERO);
                let reach = x87_add(
                    x87_load32(distance),
                    x87_m32(e.mem.u32(shape.wrapping_add(RADIUS))),
                );
                if x87_sub(reach, x87_m32(e.mem.u32(this.addr().wrapping_add(RADIUS)))) <= zero {
                    2
                } else {
                    0
                }
            })
        }
        _ => 0,
    }
}

/// The frustum test of `WithinFrustum` and `CompletelyWithinFrustum`: the sphere copied into a
/// local bound (centre word by word, radius through the x87), then `NiBound::WhichSide` for each
/// plane of the frustum's mask (+0x60, read for each plane); false at the first plane where
/// `fails` holds for the side, true otherwise.
fn frustum_test(e: &mut Engine, this: Ptr, frustum: Ptr, fails: impl Fn(u32) -> bool) -> bool {
    e.with_stack(16, |e, bound| {
        let radius = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(RADIUS)));
        copy_words(e, this.addr().wrapping_add(CENTER), bound.addr(), 3);
        e.mem.set_u32(bound.addr().wrapping_add(0xc), radius);
        for plane in 0..6u32 {
            if (1u32 << plane) & e.mem.u32(frustum.addr().wrapping_add(0x60)) == 0 {
                continue;
            }
            let side = e
                .call(
                    BOUND_WHICH_SIDE,
                    &args![bound, frustum.addr().wrapping_add(plane << 4)],
                )
                .u32();
            if fails(side) {
                return false;
            }
        }
        true
    })
}

// Typed from 00c50210
/// `BSMultiBoundSphere::WithinFrustum`: false as soon as the sphere lies on side 2 of a plane of
/// the frustum's mask, true otherwise.
pub fn within_frustum(e: &mut Engine, this: Ptr, frustum: Ptr) -> bool {
    frustum_test(e, this, frustum, |side| side == 2)
}

// Typed from 00c502a0
/// `BSMultiBoundSphere::CompletelyWithinFrustum`: false as soon as the sphere is not on side 1 of
/// a plane of the frustum's mask, true otherwise.
pub fn completely_within_frustum(e: &mut Engine, this: Ptr, frustum: Ptr) -> bool {
    frustum_test(e, this, frustum, |side| side != 1)
}

// Typed from 00c50330
/// `BSMultiBoundSphere::GetNiBound`: the centre and the radius (through the x87) into the bound at
/// `out`.
pub fn get_ni_bound(e: &mut Engine, this: Ptr, out: Ptr) {
    let radius = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(RADIUS)));
    copy_words(e, this.addr().wrapping_add(CENTER), out.addr(), 3);
    e.mem.set_u32(out.addr().wrapping_add(0xc), radius);
}

// Typed from 00c50370
/// `BSMultiBoundSphere::MakeDebugGeom`: does nothing (the exe's `RET 0x18`).
#[allow(clippy::too_many_arguments)]
pub fn make_debug_geom(
    _e: &mut Engine,
    _this: Ptr,
    _lines: Ptr,
    _triangles: Ptr,
    _color_0: u32,
    _color_1: u32,
    _color_2: u32,
    _color_3: u32,
) {
}

// Typed from 00c50380
/// `BSMultiBoundSphere::QPointWithin`: whether the radius is greater than the distance from the
/// centre to `point` (`point - centre`, then its length stored as a float); an unordered pair is
/// not.
pub fn q_point_within(e: &mut Engine, this: Ptr, point: Ptr) -> bool {
    e.with_stack(12, |e, offset| {
        typed_call!(
            pathing::FAMILY,
            0x0043_9ef0,
            pathing::point::subtract(
                e,
                point.cast(),
                offset.cast(),
                Ptr::new(this.addr().wrapping_add(CENTER))
            )
        );
        let distance = x87_store32(f64::from(typed_call!(
            pathing::FAMILY,
            0x0045_7990,
            pathing::point::length(e, offset.cast())
        )));
        x87_load32(e.mem.u32(this.addr().wrapping_add(RADIUS))) > x87_load32(distance)
    })
}
