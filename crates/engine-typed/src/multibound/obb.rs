//! `BSMultiBoundOBB`: the oriented multibound box (`BSMultiBoundAABB` plus an `Axis` matrix at
//! +0x24, 0x48 bytes, vtable `0101e9a4`). Its members, streaming, viewer strings, and the bound and
//! frustum tests, following the translation's x87 order exactly.
//!
//! **Floats.** These run on the main thread and on the AI threads (the culling walk reaches the
//! bound tests from both), so the family's row is `Threads::Both`: every x87 step goes through
//! [`engine_core::x87`], and a float the exe copies with `FLD`/`FSTP` is quieted as the load does.

use super::{sphere, FAMILY};
use crate::dispatch;
use crate::pathing;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_add, x87_load32, x87_m32, x87_quiet_bits, x87_store32, x87_sub};
use engine_core::{args, typed_call, Engine};

/// `Axis` (the nine orientation floats), `HalfExtents` and `Center` (PC offsets).
const AXIS: u32 = 0x24;
const HALF_EXTENTS: u32 = 0x18;
const CENTER: u32 = 0x0c;
/// The vtable and the size.
const OBB_VTABLE: u32 = 0x0101_e9a4;
const OBB_SIZE: u32 = 0x48;
/// `BSMultiBoundAABB`'s constructor, `CopyMembers`, `LoadBinary`, `SaveBinary`, `IsEqual`,
/// `GetViewerStrings` and `GetVertices`.
const AABB_CONSTRUCT: u32 = 0x00c3_7ec0;
const AABB_COPY_MEMBERS: u32 = 0x00c3_7f70;
const AABB_LOAD_BINARY: u32 = 0x00c3_7fc0;
const AABB_SAVE_BINARY: u32 = 0x00c3_8050;
const AABB_IS_EQUAL: u32 = 0x00c3_8090;
const AABB_GET_VIEWER_STRINGS: u32 = 0x00c3_8220;
/// `NiMatrix3::LoadBinary`, `SaveBinary`, `operator==` and `GetViewerString`.
const MATRIX_LOAD_BINARY: u32 = 0x00a5_9a30;
const MATRIX_SAVE_BINARY: u32 = 0x00a5_9a90;
const MATRIX_EQUALS: u32 = 0x004d_9ae0;
const MATRIX_GET_VIEWER_STRING: u32 = 0x00a5_98f0;
/// `NiGetViewerString` and the word at `01202818` it is given.
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
const TYPE_NAME_WORD: u32 = 0x0120_2818;
/// Adds a string to the viewer strings (the strings, the address of a word holding it).
const ADD_VIEWER_STRING: u32 = 0x0096_a610;
/// `"Axis"`.
const AXIS_LABEL: u32 = 0x0104_4b20;
/// `NiPlane::NiPlane` (no arguments).
const PLANE_CONSTRUCT: u32 = 0x00a6_9940;
/// The `double` 0.0 and `QPointWithin`'s tolerance.
const ZERO: u32 = 0x0101_2060;
const TOLERANCE: u32 = 0x0101_6408;
/// The point the exe initialises its axis locals with (`011f426c`).
const START_POINT: u32 = 0x011f_426c;
/// `NiTriShapeData::GetTriList`.
const GET_TRI_LIST: u32 = 0x00a7_b850;
/// The four colour words of the debug lines (`011a9be0`).
const LINE_COLOR: u32 = 0x011a_9be0;
/// Vtable slots: `QType`, `CheckBound` for a bound sphere, `GetNiBound`.
const SLOT_TYPE: u32 = 0x8c;
const SLOT_CHECK_BOUND_SPHERE: u32 = 0x98;
const SLOT_GET_NI_BOUND: u32 = 0xa4;
/// The box's edges and triangles as vertex indices.
const EDGE_VERTICES: [u16; 24] = [
    0, 1, 0, 2, 1, 3, 3, 2, 4, 5, 4, 6, 5, 7, 7, 6, 0, 4, 1, 5, 2, 6, 3, 7,
];
const TRIANGLE_VERTICES: [u16; 36] = [
    2, 3, 1, 2, 1, 0, 5, 7, 6, 5, 6, 4, 7, 2, 6, 7, 3, 2, 4, 0, 5, 5, 0, 1, 6, 0, 4, 6, 2, 0, 3, 7,
    1, 7, 5, 1,
];

/// Copies `count` words (`MOV` copies: no quieting).
fn copy_words(e: &mut Engine, from: u32, to: u32, count: u32) {
    for word in 0..count {
        let value = e.mem.u32(from.wrapping_add(4 * word));
        e.mem.set_u32(to.wrapping_add(4 * word), value);
    }
}

/// Fills the three words at `to` from the start point, as the exe initialises a local point.
fn start_point(e: &mut Engine, to: u32) {
    copy_words(e, START_POINT, to, 3);
}

/// Writes axis `axis` (column `axis` of `Axis`) to the point at `to`, each float copied through
/// the x87.
fn load_axis(e: &mut Engine, this: Ptr, axis: u32, to: u32) {
    for row in 0..3 {
        let value = e
            .mem
            .u32(this.addr().wrapping_add(AXIS + 4 * axis + 12 * row));
        e.mem
            .set_u32(to.wrapping_add(4 * row), x87_quiet_bits(value));
    }
}

/// `FLD float; FSTP double; CALL fabs; FSTP float`: the float's magnitude as the exe stores it.
fn float_abs(e: &mut Engine, bits: u32) -> u32 {
    let magnitude = typed_call!(
        crate::crt::FAMILY,
        0x00ec_6cde,
        crate::crt::math::fabs(e, x87_load32(bits))
    );
    x87_store32(magnitude)
}

/// The plane test of `CheckBound` and `QPointWithin`: for plane `plane` of the three at `planes`,
/// `|Dot(normal, point) - constant|` minus the half extent on that axis, compared with `limit`:
/// true when above it (an unordered value is not).
fn plane_distance_exceeds(
    e: &mut Engine,
    this: Ptr,
    planes: u32,
    plane: u32,
    point: u32,
    limit: f64,
) -> bool {
    let normal = planes.wrapping_add(0x10 * plane);
    let dot = f64::from(typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x004b_6190,
        engine_core::typed::leaf::point3_dot(e, normal, point)
    ));
    let offset = x87_store32(x87_sub(dot, x87_m32(e.mem.u32(normal.wrapping_add(0xc)))));
    let distance = x87_quiet_bits(float_abs(e, offset));
    let extent = e
        .mem
        .u32(this.addr().wrapping_add(HALF_EXTENTS + 4 * plane));
    x87_sub(x87_load32(distance), x87_m32(extent)) > limit
}

/// The three planes of the box in a 48-byte local, passed to `body`.
fn with_planes<R>(e: &mut Engine, this: Ptr, body: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(0x30, |e, planes| {
        for plane in 0..3 {
            e.call(
                PLANE_CONSTRUCT,
                &args![planes.addr().wrapping_add(0x10 * plane)],
            );
        }
        typed_call!(FAMILY, 0x00c3_7e00, get_planes(e, this, planes));
        body(e, planes.addr())
    })
}

// Typed from 00c36430
/// Forwards `this` and the stream to `00c38000`, the shared `LinkObject` body.
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(FAMILY, 0x00c3_8000, sphere::link_object_a(e, this, stream));
}

// Typed from 00c36310
/// `BSMultiBoundOBB::BSMultiBoundOBB`: the `BSMultiBoundAABB` constructor, then the class's
/// vtable. Answers `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(AABB_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr(), OBB_VTABLE);
    this
}

/// `operator new(0x48)` and the constructor when the block is not null.
fn new_obb(e: &mut Engine) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBB_SIZE)
    );
    if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(FAMILY, 0x00c3_6310, construct(e, Ptr::new(block)))
    }
}

// Typed from 00c36330
/// `BSMultiBoundOBB::CreateClone`: a new box, then this box's members copied into it
/// (`CopyMembers` runs on a null clone too). Answers the clone.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let clone = new_obb(e);
    typed_call!(FAMILY, 0x00c3_63c0, copy_members(e, this, clone, cloning));
    clone
}

// Typed from 00c363c0
/// `BSMultiBoundOBB::CopyMembers`: the `BSMultiBoundAABB` part, then the nine `Axis` words.
pub fn copy_members(e: &mut Engine, this: Ptr, clone: Ptr, cloning: Ptr) {
    e.call(AABB_COPY_MEMBERS, &args![this, clone, cloning]);
    copy_words(
        e,
        this.addr().wrapping_add(AXIS),
        clone.addr().wrapping_add(AXIS),
        9,
    );
}

// Typed from 00c36400
/// `BSMultiBoundOBB::LoadBinary`: the `BSMultiBoundAABB` part, then `Axis`.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(AABB_LOAD_BINARY, &args![this, stream]);
    e.call(
        MATRIX_LOAD_BINARY,
        &args![this.addr().wrapping_add(AXIS), stream],
    );
}

// Typed from 00c36450
/// `BSMultiBoundOBB::RegisterStreamables`: the body at `00c38020`, its byte normalized.
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x00c3_8020,
        sphere::register_streamables_a(e, this, stream)
    )
}

// Typed from 00c36480
/// `BSMultiBoundOBB::SaveBinary`: the `BSMultiBoundAABB` part, then `Axis`.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(AABB_SAVE_BINARY, &args![this, stream]);
    e.call(
        MATRIX_SAVE_BINARY,
        &args![this.addr().wrapping_add(AXIS), stream],
    );
}

// Typed from 00c364b0
/// `BSMultiBoundOBB::IsEqual`: the `BSMultiBoundAABB` test, and when it holds the two `Axis`
/// matrices compared.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let equal = e.call(AABB_IS_EQUAL, &args![this, other]).bool();
    if !equal {
        return false;
    }
    e.call(
        MATRIX_EQUALS,
        &args![
            this.addr().wrapping_add(AXIS),
            other.addr().wrapping_add(AXIS)
        ],
    )
    .bool()
}

// Typed from 00c36500
/// The class's stream creator: a new box, constructed; null when the allocation fails.
pub fn create(e: &mut Engine) -> Ptr {
    new_obb(e)
}

/// Adds `string` to `strings` through a local word holding it.
fn add_viewer_string(e: &mut Engine, strings: Ptr, string: u32) {
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), string);
        e.call(ADD_VIEWER_STRING, &args![strings, local]);
    });
}

// Typed from 00c36580
/// `BSMultiBoundOBB::GetViewerStrings`: the `BSMultiBoundAABB` strings, the string of the word
/// at `01202818`, then `Axis`'s string with `"Axis"`, each added through `0096a610`.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(AABB_GET_VIEWER_STRINGS, &args![this, strings]);
    let type_name = e.mem.u32(TYPE_NAME_WORD);
    let first = e.call(GET_VIEWER_STRING, &args![type_name]).u32();
    add_viewer_string(e, strings, first);
    let second = e
        .call(
            MATRIX_GET_VIEWER_STRING,
            &args![this.addr().wrapping_add(AXIS), AXIS_LABEL],
        )
        .u32();
    add_viewer_string(e, strings, second);
}

// Typed from 00c365e0
/// Vtable slot 0x8c (`QType`): 2, the oriented box.
pub fn q_type(_e: &mut Engine, _this: Ptr) -> u32 {
    2
}

// Typed from 00c365f0
/// `BSMultiBoundOBB::CheckBound` for a bound sphere (slot 0x98): per axis, the centre distance
/// along it against the half extent minus the radius (inside) and plus it (touching); 2 when
/// inside, else 1 when touching, else 0.
pub fn check_bound(e: &mut Engine, this: Ptr, sphere: Ptr) -> u32 {
    let center = this.addr().wrapping_add(CENTER);
    e.with_stack(48, |e, locals| {
        let sphere_center = locals.addr();
        copy_words(e, sphere.addr(), sphere_center, 3);
        let radius = x87_quiet_bits(e.mem.u32(sphere.addr().wrapping_add(0xc)));
        let mut inside = true;
        let mut touching = true;
        let axes = [
            locals.addr().wrapping_add(12),
            locals.addr().wrapping_add(24),
            locals.addr().wrapping_add(36),
        ];
        for axis in axes {
            start_point(e, axis);
        }
        let zero: f64 = e.global(ZERO);
        for (index, axis) in (0u32..).zip(axes) {
            if index > 0 && !inside && !touching {
                break;
            }
            load_axis(e, this, index, axis);
            let own = f64::from(typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x004b_6190,
                engine_core::typed::leaf::point3_dot(e, axis, center)
            ));
            let other = f64::from(typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x004b_6190,
                engine_core::typed::leaf::point3_dot(e, sphere_center, axis)
            ));
            let offset = x87_store32(x87_sub(other, own));
            let distance = x87_m32(x87_quiet_bits(float_abs(e, offset)));
            let extent = x87_load32(
                e.mem
                    .u32(this.addr().wrapping_add(HALF_EXTENTS + 4 * index)),
            );
            if inside {
                let reach = x87_sub(extent, x87_m32(radius));
                inside &= x87_sub(distance, reach) <= zero;
            }
            let reach = x87_add(
                x87_load32(
                    e.mem
                        .u32(this.addr().wrapping_add(HALF_EXTENTS + 4 * index)),
                ),
                x87_m32(radius),
            );
            touching &= x87_sub(distance, reach) <= zero;
        }
        if inside {
            2
        } else {
            u32::from(touching)
        }
    })
}

/// Each of the eight vertices at `vertices` must lie within this box's half extents (vertex by
/// vertex, axis by axis): 0 as soon as one does not, else 2.
fn vertices_within(e: &mut Engine, this: Ptr, vertices: u32) -> u32 {
    let zero: f64 = e.global(ZERO);
    with_planes(e, this, |e, planes| {
        for vertex in 0..8u32 {
            for plane in 0..3u32 {
                if plane_distance_exceeds(
                    e,
                    this,
                    planes,
                    plane,
                    vertices.wrapping_add(12 * vertex),
                    zero,
                ) {
                    return 0;
                }
            }
        }
        2
    })
}

// Typed from 00c369b0
/// `BSMultiBoundOBB::CheckBound` for another bound (slot 0x94): by the shape's `QType`. Type 1:
/// the axis-aligned box's vertices must all lie within this box: 2, else 0. Type 2: the same for
/// the oriented box. Type 3: the shape's `GetNiBound` fills a bound that this box's slot 0x98
/// checks, and its result is returned. Any other type: 0.
pub fn check_bound_other(e: &mut Engine, this: Ptr, other: Ptr) -> u32 {
    let shape = e.mem.u32(other.addr().wrapping_add(0xc));
    match e.vcall(shape, SLOT_TYPE, &[]).u32() {
        1 => {
            let shape = e.mem.u32(other.addr().wrapping_add(0xc));
            e.with_stack(96, |e, vertices| {
                typed_call!(
                    dispatch::FAMILY,
                    0x00c3_9270,
                    dispatch::math::box_corners(e, Ptr::new(shape), vertices)
                );
                vertices_within(e, this, vertices.addr())
            })
        }
        2 => {
            let shape = e.mem.u32(other.addr().wrapping_add(0xc));
            e.with_stack(96, |e, vertices| {
                typed_call!(
                    FAMILY,
                    0x00c3_7a00,
                    get_vertices(e, Ptr::new(shape), vertices)
                );
                vertices_within(e, this, vertices.addr())
            })
        }
        3 => {
            let shape = e.mem.u32(other.addr().wrapping_add(0xc));
            e.with_stack(16, |e, bound| {
                e.vcall(shape, SLOT_GET_NI_BOUND, &args![bound]);
                e.vcall(this.addr(), SLOT_CHECK_BOUND_SPHERE, &args![bound])
                    .u32()
            })
        }
        _ => 0,
    }
}

// Typed from 00c36f20
/// `BSMultiBoundOBB::WithinFrustum`: the eight vertices tested against each plane of the
/// frustum's mask; false as soon as all tested vertices of a plane test 2 ("outside"). When the
/// third half extent is 0.0 only the odd vertices are tested.
pub fn within_frustum(e: &mut Engine, this: Ptr, frustum: Ptr) -> bool {
    e.with_stack(96, |e, vertices| {
        let zero: f64 = e.global(ZERO);
        let flat = x87_load32(e.mem.u32(this.addr().wrapping_add(0x20))) == zero;
        typed_call!(FAMILY, 0x00c3_7a00, get_vertices(e, this, vertices));
        for plane in 0..6u32 {
            if (1u32 << plane) & e.mem.u32(frustum.addr().wrapping_add(0x60)) == 0 {
                continue;
            }
            let mut all_outside = true;
            for vertex in 0..8u32 {
                if flat && vertex & 1 == 0 {
                    continue;
                }
                let side = typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0049_da80,
                    engine_core::typed::leaf::plane_side(
                        e,
                        frustum.addr().wrapping_add(plane << 4),
                        vertices.addr().wrapping_add(12 * vertex)
                    )
                );
                if side != 2 {
                    all_outside = false;
                }
            }
            if all_outside {
                return false;
            }
        }
        true
    })
}

// Typed from 00c37050
/// `BSMultiBoundOBB::CompletelyWithinFrustum`: false as soon as any vertex tests 2 against any
/// plane of the frustum's mask, true otherwise.
pub fn completely_within_frustum(e: &mut Engine, this: Ptr, frustum: Ptr) -> bool {
    e.with_stack(96, |e, vertices| {
        typed_call!(FAMILY, 0x00c3_7a00, get_vertices(e, this, vertices));
        for plane in 0..6u32 {
            if (1u32 << plane) & e.mem.u32(frustum.addr().wrapping_add(0x60)) == 0 {
                continue;
            }
            for vertex in 0..8u32 {
                let side = typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0049_da80,
                    engine_core::typed::leaf::plane_side(
                        e,
                        frustum.addr().wrapping_add(plane << 4),
                        vertices.addr().wrapping_add(12 * vertex)
                    )
                );
                if side == 2 {
                    return false;
                }
            }
        }
        true
    })
}

// Typed from 00c37110
/// Vtable slot 0xa4 (`GetNiBound`): the bound at `out` gets the centre and, as the radius, the
/// length of the half extents.
pub fn get_ni_bound(e: &mut Engine, this: Ptr, out: Ptr) {
    let length = f64::from(typed_call!(
        pathing::FAMILY,
        0x0045_7990,
        pathing::point::length(e, Ptr::new(this.addr().wrapping_add(HALF_EXTENTS)))
    ));
    let radius = x87_store32(length);
    copy_words(e, this.addr().wrapping_add(CENTER), out.addr(), 3);
    e.mem
        .set_u32(out.addr().wrapping_add(0xc), x87_quiet_bits(radius));
}

// Typed from 00c37150
/// `BSMultiBoundOBB::MakeDebugGeom` (slot 0xa8): fills two debug geometries from the box's eight
/// vertices. `lines` gets its position set to the centre and 24 line vertices (each edge's two
/// vertices relative to the centre) written into its data (positions at +0x20, colours at +0x28,
/// flags at +0x40), coloured with the four words at `011a9be0` and flagged 1, 0 per edge.
/// `triangles` gets the same position, 36 vertices (12 triangles) coloured with the four given
/// words, and its triangle list filled with the indices 0..35.
#[allow(clippy::too_many_arguments)]
pub fn make_debug_geom(
    e: &mut Engine,
    this: Ptr,
    lines: Ptr,
    triangles: Ptr,
    color_0: u32,
    color_1: u32,
    color_2: u32,
    color_3: u32,
) {
    let center = this.addr().wrapping_add(CENTER);
    e.with_stack(96, |e, vertices| {
        typed_call!(FAMILY, 0x00c3_7a00, get_vertices(e, this, vertices));
        let triangle_color = [color_0, color_1, color_2, color_3];
        let line_color = [
            e.mem.u32(LINE_COLOR),
            e.mem.u32(LINE_COLOR.wrapping_add(4)),
            e.mem.u32(LINE_COLOR.wrapping_add(8)),
            e.mem.u32(LINE_COLOR.wrapping_add(12)),
        ];
        let line_data = e.mem.u32(lines.addr().wrapping_add(0xb8));
        let positions = e.mem.u32(line_data.wrapping_add(0x20));
        let line_data = e.mem.u32(lines.addr().wrapping_add(0xb8));
        let colors = e.mem.u32(line_data.wrapping_add(0x28));
        let line_data = e.mem.u32(lines.addr().wrapping_add(0xb8));
        let flags = e.mem.u32(line_data.wrapping_add(0x40));
        copy_words(e, center, lines.addr().wrapping_add(0x58), 3);
        // One 12-byte temporary per subtraction call site (five in the exe).
        e.with_stack(60, |e, temporaries| {
            for edge in 0..12u32 {
                for end in 0..2u32 {
                    let slot = edge * 2 + end;
                    let vertex = u32::from(EDGE_VERTICES[slot as usize]);
                    let relative = typed_call!(
                        pathing::FAMILY,
                        0x0043_9ef0,
                        pathing::point::subtract(
                            e,
                            Ptr::new(vertices.addr().wrapping_add(12 * vertex)),
                            Ptr::new(temporaries.addr().wrapping_add(12 * end)),
                            Ptr::new(center)
                        )
                    )
                    .addr();
                    copy_words(e, relative, positions.wrapping_add(12 * slot), 3);
                    for (word, value) in (0u32..).zip(line_color) {
                        e.mem
                            .set_u32(colors.wrapping_add(16 * slot + 4 * word), value);
                    }
                }
                e.mem.set_u8(flags.wrapping_add(edge * 2), 1);
                e.mem.set_u8(flags.wrapping_add(edge * 2 + 1), 0);
            }
            let triangle_data = e.mem.u32(triangles.addr().wrapping_add(0xb8));
            let positions = e.mem.u32(triangle_data.wrapping_add(0x20));
            let triangle_data = e.mem.u32(triangles.addr().wrapping_add(0xb8));
            let colors = e.mem.u32(triangle_data.wrapping_add(0x28));
            let triangle_data = e.mem.u32(triangles.addr().wrapping_add(0xb8));
            let list = e.call(GET_TRI_LIST, &args![triangle_data]).u32();
            copy_words(e, center, triangles.addr().wrapping_add(0x58), 3);
            for triangle in 0..12u32 {
                for corner in 0..3u32 {
                    let slot = triangle * 3 + corner;
                    let vertex = u32::from(TRIANGLE_VERTICES[slot as usize]);
                    let relative = typed_call!(
                        pathing::FAMILY,
                        0x0043_9ef0,
                        pathing::point::subtract(
                            e,
                            Ptr::new(vertices.addr().wrapping_add(12 * vertex)),
                            Ptr::new(temporaries.addr().wrapping_add(24 + 12 * corner)),
                            Ptr::new(center)
                        )
                    )
                    .addr();
                    copy_words(e, relative, positions.wrapping_add(12 * slot), 3);
                    for (word, value) in (0u32..).zip(triangle_color) {
                        e.mem
                            .set_u32(colors.wrapping_add(16 * slot + 4 * word), value);
                    }
                }
                for corner in 0..3u32 {
                    let index = triangle * 3 + corner;
                    // The exe stores the index as a 16-bit word.
                    #[allow(clippy::cast_possible_truncation)]
                    e.mem.set_u16(list.wrapping_add(2 * index), index as u16);
                }
            }
        });
    });
}

// Typed from 00c378c0
/// `BSMultiBoundOBB::QPointWithin`: whether `point` lies within the box: on each axis in turn,
/// `|Dot(normal, point) - constant|` minus the half extent must not exceed the tolerance
/// `01016408` (an unordered value passes); false at the first axis where it does.
pub fn q_point_within(e: &mut Engine, this: Ptr, point: Ptr) -> bool {
    let tolerance: f64 = e.global(TOLERANCE);
    with_planes(e, this, |e, planes| {
        for plane in 0..3u32 {
            if plane_distance_exceeds(e, this, planes, plane, point.addr(), tolerance) {
                return false;
            }
        }
        true
    })
}

// Typed from 00c37a00
/// `BSMultiBoundOBB::GetVertices`: writes the eight corners of the box at `out`. The axis points
/// start as the start point, get column `i` of `Axis` copied in and are scaled in place by their
/// half extents; corner `n` is the centre plus or minus the three in turn (bit 2 of `n` makes the
/// first a subtraction, bit 1 the second, bit 0 the third).
pub fn get_vertices(e: &mut Engine, this: Ptr, out: Ptr) {
    e.with_stack(12 * (3 + 24), |e, scratch| {
        let axes = [
            scratch.addr(),
            scratch.addr().wrapping_add(12),
            scratch.addr().wrapping_add(24),
        ];
        for axis in axes {
            start_point(e, axis);
        }
        for (index, axis) in (0u32..).zip(axes) {
            load_axis(e, this, index, axis);
            let extent = x87_quiet_bits(
                e.mem
                    .u32(this.addr().wrapping_add(HALF_EXTENTS + 4 * index)),
            );
            typed_call!(
                pathing::FAMILY,
                0x0043_9180,
                pathing::point::scale_by(e, Ptr::new(axis), f32::from_bits(extent))
            );
        }
        for corner in 0..8u32 {
            let mut current = this.addr().wrapping_add(CENTER);
            for (index, axis) in (0u32..).zip(axes) {
                let temporary = scratch.addr().wrapping_add(36 + 12 * (corner * 3 + index));
                current = if corner >> (2 - index) & 1 == 0 {
                    typed_call!(
                        pathing::FAMILY,
                        0x0043_9e90,
                        pathing::point::add(
                            e,
                            Ptr::new(current),
                            Ptr::new(temporary),
                            Ptr::new(axis)
                        )
                    )
                    .addr()
                } else {
                    typed_call!(
                        pathing::FAMILY,
                        0x0043_9ef0,
                        pathing::point::subtract(
                            e,
                            Ptr::new(current),
                            Ptr::new(temporary),
                            Ptr::new(axis)
                        )
                    )
                    .addr()
                };
            }
            copy_words(e, current, out.addr().wrapping_add(12 * corner), 3);
        }
    });
}

// Typed from 00c37e00
/// `BSMultiBoundOBB::GetPlanes`: fills the three planes at `planes`: plane `i`'s normal is column
/// `i` of `Axis` (built in a local point that starts as `011f426c`, its floats copied through the
/// x87 and then word by word), its constant `Dot(normal, centre)` stored as a float and copied.
pub fn get_planes(e: &mut Engine, this: Ptr, planes: Ptr) {
    e.with_stack(12, |e, normal| {
        for plane in 0..3u32 {
            start_point(e, normal.addr());
            load_axis(e, this, plane, normal.addr());
            let target = planes.addr().wrapping_add(0x10 * plane);
            copy_words(e, normal.addr(), target, 3);
            let dot = f64::from(typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x004b_6190,
                engine_core::typed::leaf::point3_dot(e, normal, this.addr().wrapping_add(CENTER))
            ));
            let constant = x87_store32(dot);
            e.mem
                .set_u32(target.wrapping_add(0xc), x87_quiet_bits(constant));
        }
    });
}
