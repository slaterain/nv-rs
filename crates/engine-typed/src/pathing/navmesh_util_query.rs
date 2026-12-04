//! The `navmesh_util` point-to-triangle and edge queries: the closest border edge of a point, the
//! circumcenters of a triangle, the portal triangles of a navmesh info, the height tests of a point
//! against a triangle or a grid cell, the random walkable point near a location, and the push away
//! from border edges.

use super::layout::{NavMesh, NavMeshTriangle};
use super::{copy_point, double_global, float, float_global, navmesh, real, FAMILY, FLOAT_MAX};
use crate::culling::layout::NiPoint3;
use crate::native::{float_precision, to_float, Real};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The doubles 64 and 180 the closest-edge search takes the point's z window from (`010240c0`,
/// `0104ed58`).
const SIXTY_FOUR: u32 = 0x0102_40c0;
const ONE_EIGHTY: u32 = 0x0104_ed58;
/// The floats 0.5 (`01016248`) and 64 (`0101e6ec`), and the double 0.5 (`01011588`) of the
/// circumcenters.
const HALF: u32 = 0x0101_6248;
const HEIGHT_DOWN: u32 = 0x0101_e6ec;
const DOUBLE_HALF: u32 = 0x0101_1588;
/// The three words the random-point search starts its candidate offset from (`011f426c`).
const RANDOM_POINT_BASE: u32 = 0x011f_426c;
/// `EdgeExtraInfo::Portal.pOtherMesh` (`+4`).
const EDGE_INFO_OTHER_MESH: u32 = 0x04;

/// Callees.
/// Resets a word array to a size (`this`, size, keep buffer) and reserves room (`this`, count),
/// and appends a dword read through a pointer (`this`, pointer).
const ARRAY_SET_SIZE: u32 = 0x006f_2290;
const ARRAY_SET_RESERVED_SIZE: u32 = 0x0084_b5c0;
const ARRAY_ADD_DWORD: u32 = 0x007c_b2e0;
/// `NiPoint3::operator%` (`this`, out, other), not native anywhere.
const POINT3_CROSS: u32 = 0x004b_3800;
/// `RandomFloat(min, max)` (cdecl).
const RANDOM_FLOAT: u32 = 0x0047_6b70;

/// `BSSimpleArray::iSize` (`0044ddc0`).
#[inline(always)]
fn array_size(e: &mut Engine, array: Ptr) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array))
}

/// Address of corner `corner` of triangle `tri` of `mesh`.
fn corner_pointer(
    e: &mut Engine,
    mesh: Ptr<NavMesh>,
    tri: Ptr<NavMeshTriangle>,
    corner: u32,
) -> Ptr<NiPoint3> {
    let v = typed_call!(FAMILY, 0x0055_82d0, super::navmesh::vertex(e, tri, corner));
    typed_call!(
        FAMILY,
        0x0068_f0a0,
        super::navmesh::vertex_point(e, mesh, v)
    )
}

/// The three floats at `p` as a point.
#[inline(always)]
fn read_point(e: &Engine, p: Ptr<NiPoint3>) -> [f32; 3] {
    [
        e.get(p, NiPoint3::x),
        e.get(p, NiPoint3::y),
        e.get(p, NiPoint3::z),
    ]
}

/// The point's three floats at `p`.
#[inline(always)]
fn write_point(e: &mut Engine, p: Ptr<NiPoint3>, point: [f32; 3]) {
    e.set(p, NiPoint3::x, point[0]);
    e.set(p, NiPoint3::y, point[1]);
    e.set(p, NiPoint3::z, point[2]);
}

// Typed from 00697010
/// The closest border edge of `point`: scans the mesh's edges without a neighbour and measures each
/// midpoint's squared 2D and 3D distance from `point` (`thiscall(mesh, point, radius, out triangle,
/// out edge, flip)`). An edge qualifies when its midpoint's z lies strictly between `point.z - 64`
/// and `point.z + 180` (swapped when `flip` is set), or when its 3D squared distance is at most
/// `radius² - dz²`. The exe compares the planar distance with the previous best 3D distance, then
/// stores the new 3D distance, so later edges can replace earlier ones even when farther away. On
/// success stores the triangle at `out_triangle` (`u16`) and the edge at `out_edge` (`i32`).
#[allow(clippy::too_many_arguments)]
#[allow(clippy::cast_possible_truncation)] // the triangle index is the exe's 16-bit low word
pub fn fn_00697010(
    e: &mut Engine,
    this: Ptr<NavMesh>,
    point: Ptr,
    radius: f32,
    out_triangle: Ptr,
    out_edge: Ptr,
    flip: bool,
) -> bool {
    let mut best_triangle = 0u16;
    let mut best_edge = -1i32;
    let mut best = float_global(e, FLOAT_MAX);
    // `FLD radius; FMUL radius; FSTP`: one operation on two floats, stored.
    let radius_squared = radius * radius;
    let point_z = e.mem.f32(point.addr() + 8);
    // `FLD point.z; FSUB/FADD m64; FSTP`: one operation against one of the exe's doubles, so the
    // result taken as a double and rounded once is the exe's float on every thread.
    let (mut low, mut high) = (
        to_float(f64::from(point_z) - double_global(e, SIXTY_FOUR)),
        to_float(f64::from(point_z) + double_global(e, ONE_EIGHTY)),
    );
    if flip {
        low = to_float(f64::from(point_z) - double_global(e, ONE_EIGHTY));
        high = to_float(f64::from(point_z) + double_global(e, SIXTY_FOUR));
    }
    let half = float_global(e, HALF);
    let count = array_size(e, this.at(NavMesh::triangles).cast());
    // 0: the edge's vertex pair, 8: the vertex sum, 20: the midpoint,
    // 32: the midpoint minus the point.
    e.with_stack(48, |e, scratch| {
        let pair = scratch;
        let sum = scratch.byte_add(8);
        let midpoint = scratch.byte_add(20);
        let difference = scratch.byte_add(32);
        let mut triangle = 0u32;
        while triangle < count {
            let tri = typed_call!(
                FAMILY,
                0x0055_82f0,
                super::navmesh::triangle(e, this, triangle as u16)
            );
            let mut edge = 0i32;
            while edge < 3 {
                if typed_call!(FAMILY, 0x0068_f200, super::navmesh::has_link(e, tri, edge)) {
                    edge += 1;
                    continue;
                }
                typed_call!(
                    FAMILY,
                    0x0068_f040,
                    super::navmesh::edge_vertices(e, this, pair, triangle as u16, edge)
                );
                let first = e.mem.u32(pair.addr());
                let second = e.mem.u32(pair.addr() + 4);
                let total = typed_call!(
                    FAMILY,
                    0x0043_9e90,
                    super::point::add(
                        e,
                        Ptr::<NiPoint3>::new(first),
                        sum.cast(),
                        Ptr::<NiPoint3>::new(second)
                    )
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_bb20,
                    crate::dispatch::math::times(e, total, midpoint.cast(), half)
                );
                typed_call!(
                    FAMILY,
                    0x0043_9ef0,
                    super::point::subtract(e, midpoint.cast(), difference.cast(), point.cast())
                );
                let planar = typed_call!(
                    FAMILY,
                    0x0059_5c80,
                    super::point::length_xy_squared(e, difference.cast())
                );
                let vertical = e.mem.f32(difference.addr() + 8);
                let vertical_squared = vertical * vertical;
                let total_squared = planar + vertical_squared;
                let midpoint_z = e.mem.f32(midpoint.addr() + 8);
                // FLD radius_squared; FLD vertical_squared; FSUB; FLD total_squared; FCOMPP;
                // TEST AH,5: within when total_squared is at most the difference, computed before
                // the compare, so at the running thread's precision (a NaN fails, as unordered).
                let within = if float_precision() {
                    total_squared <= radius_squared - vertical_squared
                } else {
                    f64::from(total_squared)
                        <= f64::from(radius_squared) - f64::from(vertical_squared)
                };
                if best > planar && ((high > midpoint_z && low < midpoint_z) || within) {
                    best_triangle = triangle as u16;
                    best_edge = edge;
                    best = total_squared;
                }
                edge += 1;
            }
            triangle += 1;
        }
    });
    if best_edge == -1 {
        return false;
    }
    e.mem.set_u16(out_triangle.addr(), best_triangle);
    e.mem.set_i32(out_edge.addr(), best_edge);
    true
}

/// The circumcenter of triangle `triangle` in x and y and the largest z of its three vertices, in
/// `R` (the running thread's precision), each step stored to a float where the exe stores one.
/// With the edge vectors `a` and `b` from vertex 0, the center is `v0 + 0.5 * (b.y |a|² -
/// a.y |b|², a.x |b|² - b.x |a|²) / (a.x b.y - b.x a.y)`.
#[allow(clippy::cast_possible_truncation)] // the corner index is a byte offset's low word
fn circumcenter<R: Real>(e: &mut Engine, this: Ptr<NavMesh>, triangle: u16) -> (f32, f32, f32) {
    let mut vertices = [[0f32; 3]; 3];
    for (corner, slot) in vertices.iter_mut().enumerate() {
        let tri = typed_call!(
            FAMILY,
            0x0055_82f0,
            super::navmesh::triangle(e, this, triangle)
        );
        let vertex = corner_pointer(e, this, tri, corner as u32);
        *slot = read_point(e, vertex);
    }
    let [v0, v1, v2] = vertices;
    let (ax, ay) = (
        float(real::<R>(v1[0]) - real(v0[0])),
        float(real::<R>(v1[1]) - real(v0[1])),
    );
    let (bx, by) = (
        float(real::<R>(v2[0]) - real(v0[0])),
        float(real::<R>(v2[1]) - real(v0[1])),
    );
    let a_squared = float(real::<R>(ax) * real(ax) + real::<R>(ay) * real(ay));
    let b_squared = float(real::<R>(bx) * real(bx) + real::<R>(by) * real(by));
    let determinant = float(real::<R>(ax) * real(by) - real::<R>(bx) * real(ay));
    // `FLD m64 0.5; FLD determinant; FDIVP; FSTP`: the double loaded at the thread's precision.
    let half = R::narrow(double_global(e, DOUBLE_HALF));
    let reciprocal_half = float(half / real::<R>(determinant));
    let mut z = v2[2];
    if v1[2] <= v0[2] && v2[2] <= v0[2] {
        z = v0[2];
    } else if v2[2] <= v1[2] {
        z = v1[2];
    }
    let y = float(
        (real::<R>(ax) * real(b_squared) - real::<R>(bx) * real(a_squared)) * real(reciprocal_half)
            + real::<R>(v0[1]),
    );
    let x = float(
        real::<R>(v0[0])
            - (real::<R>(ay) * real(b_squared) - real::<R>(by) * real(a_squared))
                * real(reciprocal_half),
    );
    (x, y, z)
}

// Typed from 00697290
/// The circumcenter of triangle `triangle` in x and y, with the largest z of its three vertices,
/// stored at `result` (`thiscall(mesh, result, triangle)`). Returns `result`.
pub fn fn_00697290(e: &mut Engine, this: Ptr<NavMesh>, result: Ptr, triangle: u16) -> Ptr {
    let (x, y, z) = if float_precision() {
        circumcenter::<f32>(e, this, triangle)
    } else {
        circumcenter::<f64>(e, this, triangle)
    };
    e.with_stack(12, |e, center| {
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, center, x, y, z)
        );
        copy_point(e, center.cast(), result.cast());
    });
    result
}

// Typed from 00697440
/// The circumcenter of triangle `triangle` in x and y (as `00697290`), with z = 0, stored at the
/// three floats at `result` (`thiscall(mesh, triangle, result)`).
pub fn fn_00697440(e: &mut Engine, this: Ptr<NavMesh>, triangle: u16, result: Ptr) {
    let (x, y, _) = if float_precision() {
        circumcenter::<f32>(e, this, triangle)
    } else {
        circumcenter::<f64>(e, this, triangle)
    };
    e.mem.set_f32(result.addr(), x);
    e.mem.set_f32(result.addr() + 4, y);
    e.mem.set_f32(result.addr() + 8, 0.0);
}

// Typed from 00697590
/// `NavMesh::FindPortalTriangles` (Xbox PDB, `thiscall(mesh, info, result)`): fills the word array
/// `result` (cleared and reserved for 100 entries) with the index of every triangle that has an
/// edge whose extra info leads to the `NavMeshInfo` `info` (each triangle once). True when the
/// array is not empty.
#[allow(clippy::cast_possible_truncation)] // the triangle index is the exe's 16-bit low word
pub fn nav_mesh_find_portal_triangles(
    e: &mut Engine,
    this: Ptr<NavMesh>,
    info: Ptr,
    result: Ptr,
) -> bool {
    e.call(ARRAY_SET_SIZE, &args![result, 0u32, 1u32]);
    e.call(ARRAY_SET_RESERVED_SIZE, &args![result, 100u32]);
    let mut triangle = 0u32;
    while triangle < array_size(e, this.at(NavMesh::triangles).cast()) {
        let tri = typed_call!(
            FAMILY,
            0x0055_82f0,
            super::navmesh::triangle(e, this, triangle as u16)
        );
        if typed_call!(FAMILY, 0x0069_0e10, super::triangle::has_edge_info(e, tri)) {
            let mut edge = 0u32;
            while (edge as i32) < 3 {
                if typed_call!(FAMILY, 0x0068_f1d0, super::navmesh::edge_flag(e, tri, edge)) {
                    let slot = typed_call!(
                        FAMILY,
                        0x0068_f2c0,
                        super::navmesh::link(e, tri, edge as i32)
                    );
                    let edge_info = typed_call!(
                        FAMILY,
                        0x0069_3d30,
                        super::navmesh::edge_info_at(e, this, slot)
                    );
                    if e.mem.u32(edge_info + EDGE_INFO_OTHER_MESH) == info.addr() {
                        e.with_stack(4, |e, entry| {
                            e.mem.set_u32(entry.addr(), triangle);
                            e.call(ARRAY_ADD_DWORD, &args![result, entry]);
                        });
                        break;
                    }
                }
                edge += 1;
            }
        }
        triangle += 1;
    }
    array_size(e, result) != 0
}

// Typed from 00697670
/// Whether `00696a50` finds a triangle for `point` (`thiscall(mesh, point, second)`); `second` is
/// passed on as its callback.
pub fn fn_00697670(e: &mut Engine, this: Ptr<NavMesh>, point: Ptr, second: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x0069_6a50,
        super::navmesh::triangle_for(e, this, point.cast(), second.addr())
    ) != navmesh::NO_TRIANGLE
}

// Typed from 006976a0
/// The `EdgeExtraInfo` of edge `edge` of triangle `triangle` (`thiscall(mesh, triangle, edge)`),
/// created when the edge has none (a new info is appended to the mesh and the edge's slot and flag
/// are set to it), then reset to "no other mesh" (`pOtherMesh` 0, triangle `0xFFFF`). Returns the
/// info.
#[allow(clippy::cast_possible_truncation)] // the triangle index is the exe's 16-bit low word
pub fn fn_006976a0(e: &mut Engine, this: Ptr<NavMesh>, triangle: u16, edge: i32) -> Ptr {
    let mut info = Ptr::new(typed_call!(
        FAMILY,
        0x0068_f230,
        super::navmesh::edge_info(e, this, triangle, edge)
    ));
    if info.is_null() {
        let index = e.with_stack(12, |e, fresh| {
            typed_call!(
                FAMILY,
                0x0069_23c0,
                super::arrays::element_ctor_23c0(e, fresh)
            );
            typed_call!(
                FAMILY,
                0x0069_1020,
                super::navmesh_records::append_edge_info(e, this, fresh)
            ) as u16
        });
        let tri = typed_call!(
            FAMILY,
            0x0055_8dd0,
            super::navmesh::triangle_at(e, this.at(NavMesh::triangles), u32::from(triangle))
        );
        typed_call!(
            FAMILY,
            0x0069_0e30,
            super::triangle::set_edge_info(e, tri, edge as u32, index)
        );
        info = Ptr::new(typed_call!(
            FAMILY,
            0x0068_f230,
            super::navmesh::edge_info(e, this, triangle, edge)
        ));
    }
    e.mem.set_u32(info.addr() + EDGE_INFO_OTHER_MESH, 0);
    e.mem.set_u16(info.addr() + 8, 0xffff);
    info
}

// Typed from 00697730
/// The ray test of a point against triangle `triangle` (`thiscall(mesh, triangle, point, height,
/// first limit, second limit)`): gathers the triangle's three vertices (`NiPoint3` copies) and calls
/// `006b9cf0` (cdecl) with them, `point`, the out float `height` and the two limits. Returns its
/// result.
#[allow(clippy::too_many_arguments)]
pub fn fn_00697730(
    e: &mut Engine,
    this: Ptr<NavMesh>,
    triangle: u16,
    point: Ptr,
    height: Ptr,
    first_limit: f32,
    second_limit: f32,
) -> bool {
    let tri = typed_call!(
        FAMILY,
        0x0055_82f0,
        super::navmesh::triangle(e, this, triangle)
    );
    e.with_stack(36, |e, scratch| {
        for corner in 0..3u32 {
            let vertex = corner_pointer(e, this, tri, corner);
            copy_point(e, vertex, scratch.byte_add(12 * corner).cast());
        }
        typed_call!(
            FAMILY,
            0x006b_9cf0,
            super::pov::height_in(
                e,
                scratch.cast(),
                scratch.byte_add(12).cast(),
                scratch.byte_add(24).cast(),
                point.cast(),
                height,
                first_limit,
                second_limit
            )
        )
    })
}

// Typed from 00697810
/// As `00697730` with both limits `FLT_MAX` (`thiscall(mesh, triangle, point, height, callback)`).
/// When `callback` is not null and the ray hits, `callback`'s virtual slot 0 is called with `point`,
/// the mesh, the triangle and the hit point (`point` with its z raised by the height) and its result
/// is returned; the plain hit result otherwise.
#[allow(clippy::assign_op_pattern)] // `FADD` loads the old value first; the NaN payload it makes matters
pub fn fn_00697810(
    e: &mut Engine,
    this: Ptr<NavMesh>,
    triangle: u16,
    point: Ptr,
    height: Ptr,
    callback: Ptr,
) -> bool {
    let limit = float_global(e, FLOAT_MAX);
    if callback.is_null() {
        return typed_call!(
            FAMILY,
            0x0069_7730,
            fn_00697730(e, this, triangle, point, height, limit, limit)
        );
    }
    let hit = typed_call!(
        FAMILY,
        0x0069_7730,
        fn_00697730(e, this, triangle, point, height, limit, limit)
    );
    if !hit {
        return false;
    }
    let mut hit_point = read_point(e, point.cast());
    // `FLD hit.z; FLD height; FADDP; FSTP`: one operation on two floats, stored.
    hit_point[2] = hit_point[2] + e.mem.f32(height.addr());
    e.with_stack(12, |e, slot| {
        write_point(e, slot.cast(), hit_point);
        e.vcall(
            callback.addr(),
            0,
            &args![point, this, triangle as u32, slot],
        )
        .bool()
    })
}

// Typed from 00697b70
/// Whether the point at `point` lies over any triangle of its grid cell
/// (`thiscall(mesh, point, above, below, height out)`): `00697980` with `above` and `below`; the
/// first triangle that does stores its height at `height_out`. False when the grid has no list for
/// the point.
pub fn fn_00697b70(
    e: &mut Engine,
    this: Ptr<NavMesh>,
    point: Ptr,
    above: f32,
    below: f32,
    height_out: Ptr,
) -> bool {
    e.with_stack(4, |e, list_slot| {
        typed_call!(
            FAMILY,
            0x0069_d370,
            super::navmesh::grid_cell_at(e, this.at(NavMesh::grid), point.cast(), list_slot)
        );
        let list = e.mem.u32(list_slot.addr());
        if list == 0 {
            return false;
        }
        let count = array_size(e, Ptr::<()>::new(list));
        let mut index = 0u32;
        while index < count {
            let slot = typed_call!(
                FAMILY,
                0x0069_dec0,
                super::search::list_element(e, Ptr::new(list), index)
            );
            let triangle = e.mem.u16(slot);
            if typed_call!(
                FAMILY,
                0x0069_7980,
                super::navmesh::triangle_z(
                    e,
                    this,
                    triangle,
                    point.cast(),
                    above,
                    below,
                    height_out
                )
            ) {
                return true;
            }
            index += 1;
        }
        false
    })
}

// Typed from 00697c10
/// A random walkable point near `point` (`thiscall(mesh, point, radius, result)`): up to 8 times
/// draws a point in a disc of radius `radius` (x uniform in `[-r, r]`, y uniform in the chord at
/// that x, z from the static vector `011f426c`) and keeps the first whose position (added to `point`)
/// is over a triangle (`00697670`); then adds `point` to it, pushes it away from nearby border edges
/// (`00697d40`, 64 units) and stores it at `result`. False (nothing stored) if all 8 draws miss.
pub fn fn_00697c10(
    e: &mut Engine,
    this: Ptr<NavMesh>,
    point: Ptr,
    radius: f32,
    result: Ptr,
) -> bool {
    e.with_stack(48, |e, scratch| {
        // 0: the candidate offset, 12: candidate + point, 24: the pushed point.
        let offset = scratch;
        let moved = scratch.byte_add(12);
        let pushed = scratch.byte_add(24);
        for word in 0..3 {
            let value = e.mem.u32(RANDOM_POINT_BASE + 4 * word);
            e.mem.set_u32(offset.addr() + 4 * word, value);
        }
        let mut found = false;
        let mut attempt = 0u32;
        while attempt < 8 && !found {
            let x = e.call(RANDOM_FLOAT, &args![-radius, radius]).f32();
            // `FLD radius; FMUL; FLD x; FMUL; FSUB; FSTP`: a difference of products, stored, so at
            // the running thread's precision.
            let remaining = if float_precision() {
                radius * radius - x * x
            } else {
                to_float(f64::from(radius) * f64::from(radius) - f64::from(x) * f64::from(x))
            };
            let half_chord = typed_call!(FAMILY, 0x0040_19b0, super::point::root(e, remaining));
            let y = e.call(RANDOM_FLOAT, &args![-half_chord, half_chord]).f32();
            e.mem.set_f32(offset.addr(), x);
            e.mem.set_f32(offset.addr() + 4, y);
            let candidate = typed_call!(
                FAMILY,
                0x0043_9e90,
                super::point::add(e, offset.cast(), moved.cast(), point.cast())
            );
            found = typed_call!(
                FAMILY,
                0x0069_7670,
                fn_00697670(e, this, candidate.cast(), Ptr::NULL)
            );
            attempt += 1;
        }
        if !found {
            return false;
        }
        typed_call!(
            FAMILY,
            0x0063_c8a0,
            super::point::add_to(e, offset.cast(), point.cast())
        );
        let limit = float_global(e, HEIGHT_DOWN);
        let adjusted = typed_call!(
            FAMILY,
            0x0069_7d40,
            fn_00697d40(e, this, pushed, offset, limit)
        );
        let value = read_point(e, adjusted.cast());
        write_point(e, result.cast(), value);
        true
    })
}

// Typed from 00697d40
/// Pushes the point at `position` away from the border edges of the mesh near it
/// (`thiscall(mesh, result, position, distance)`): finds the triangle under the position
/// (`00696a50`); for each of its edges that has no neighbour, and for each border edge of its
/// neighbours, whose distance to the position (`006b9940`) is less than `distance`, moves the result
/// by the triangle's unit normal crossed with the edge vector, normalized and scaled by `distance -
/// edge distance`. The result (the position when no triangle is found) is stored at `result`;
/// returns `result`.
pub fn fn_00697d40(
    e: &mut Engine,
    this: Ptr<NavMesh>,
    result: Ptr,
    position: Ptr,
    distance: f32,
) -> Ptr {
    let mut moved = read_point(e, position.cast());
    let found = typed_call!(
        FAMILY,
        0x0069_6a50,
        super::navmesh::triangle_for(e, this, position.cast(), 0)
    );
    if found != navmesh::NO_TRIANGLE {
        // 0: moved point, 12: normal, 24: edge vector, 36: cross product,
        // 48: scaled push, 64: the edge's vertex pair.
        e.with_stack(80, |e, scratch| {
            let normal = scratch.byte_add(12);
            let edge_vector = scratch.byte_add(24);
            let cross = scratch.byte_add(36);
            let push = scratch.byte_add(48);
            let pair = scratch.byte_add(64);
            let mut neighbours = [0u16; 3];
            let mut neighbour_count = 0usize;
            let tri = typed_call!(
                FAMILY,
                0x0055_82f0,
                super::navmesh::triangle(e, this, found)
            );
            let apply = |e: &mut Engine, triangle: u16, edge: i32, moved: &mut [f32; 3]| {
                typed_call!(
                    FAMILY,
                    0x0068_f040,
                    super::navmesh::edge_vertices(e, this, pair, triangle, edge)
                );
                let first = e.mem.u32(pair.addr());
                let second = e.mem.u32(pair.addr() + 4);
                let edge_distance = typed_call!(
                    FAMILY,
                    0x006b_9940,
                    super::geometry::distance_to_line(
                        e,
                        position.cast(),
                        Ptr::<NiPoint3>::new(first),
                        Ptr::<NiPoint3>::new(second)
                    )
                );
                if distance > edge_distance {
                    typed_call!(
                        FAMILY,
                        0x0069_71e0,
                        super::navmesh::plane_normal(e, this, normal.cast(), triangle)
                    );
                    let difference = typed_call!(
                        FAMILY,
                        0x0043_9ef0,
                        super::point::subtract(
                            e,
                            Ptr::<NiPoint3>::new(first),
                            edge_vector.cast(),
                            Ptr::<NiPoint3>::new(second)
                        )
                    );
                    e.call(POINT3_CROSS, &args![normal, cross, difference]);
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x004a_0c10,
                        crate::dispatch::math::normalize(e, cross.cast())
                    );
                    // `FLD distance; FLD edge_distance; FSUBP; FSTP`: one operation, stored.
                    let strength = distance - edge_distance;
                    let scaled = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0045_bb20,
                        crate::dispatch::math::times(e, cross.cast(), push.cast(), strength)
                    );
                    write_point(e, scratch.cast(), *moved);
                    typed_call!(
                        FAMILY,
                        0x0063_c8a0,
                        super::point::add_to(e, scratch.cast(), scaled)
                    );
                    *moved = read_point(e, scratch.cast());
                }
            };
            for edge in 0..3i32 {
                let mut neighbour = navmesh::NO_TRIANGLE;
                if !typed_call!(
                    FAMILY,
                    0x0068_f1d0,
                    super::navmesh::edge_flag(e, tri, edge as u32)
                ) {
                    neighbour =
                        typed_call!(FAMILY, 0x0068_f2c0, super::navmesh::link(e, tri, edge));
                }
                if neighbour != navmesh::NO_TRIANGLE {
                    neighbours[neighbour_count] = neighbour;
                    neighbour_count += 1;
                } else {
                    apply(e, found, edge, &mut moved);
                }
            }
            for &neighbour in &neighbours[..neighbour_count] {
                let neighbour_tri = typed_call!(
                    FAMILY,
                    0x0055_82f0,
                    super::navmesh::triangle(e, this, neighbour)
                );
                for edge in 0..3i32 {
                    if !typed_call!(
                        FAMILY,
                        0x0068_f1d0,
                        super::navmesh::edge_flag(e, neighbour_tri, edge as u32)
                    ) && typed_call!(
                        FAMILY,
                        0x0068_f2c0,
                        super::navmesh::link(e, neighbour_tri, edge)
                    ) == navmesh::NO_TRIANGLE
                    {
                        apply(e, neighbour, edge, &mut moved);
                    }
                }
            }
        });
    }
    write_point(e, result.cast(), moved);
    result
}
