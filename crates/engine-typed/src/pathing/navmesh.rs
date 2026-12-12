//! The navmesh: its triangles, vertices and edges, the edge that matches one across meshes, the
//! triangle under a point and the height on it, the grid of triangle lists, and the navmesh infos.

use super::layout::{
    link_field, vertex_field, CutterEdge, EdgeInfo, MeshEdge, NavMesh, NavMeshGrid, NavMeshInfo,
    NavMeshPortal, NavMeshTriangle, PathingAvoidNode, Point2, SimpleArray, StaticAvoidNode,
};
use super::{
    copy_point, double_global, float, float_global, get, low_word, real, FAMILY, FLOAT_MAX,
};
use crate::culling::layout::NiPoint3;
use crate::native::{float_precision, to_float, Real};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::types::NiTPointerMap;
use engine_core::x87::{fistp_chop64, x87_quiet};
use engine_core::{args, typed_call, Engine};

/// Constructs the portal record before its data is loaded.
// Typed from 00692870
pub fn portal_new(e: &mut Engine, this: Ptr<NavMeshPortal>) -> Ptr<NavMeshPortal> {
    e.set(this, NavMeshPortal::mesh, 0);
    e.set(this, NavMeshPortal::triangle, u16::MAX);
    this
}

/// The float 1/3 the centre scales by (`0102f200`).
const ONE_THIRD: u32 = 0x0102_f200;
/// `-FLT_MAX` (`01015f5c`).
const FLOAT_LOWEST: u32 = 0x0101_5f5c;
/// The doubles 50, -180, 64 and 40 the triangle search compares heights with.
const ABOVE_WATER: u32 = 0x0101_e2c0;
const LOWEST_HEIGHT: u32 = 0x0106_b160;
const HIGHEST_HEIGHT: u32 = 0x0102_40c0;
const CLOSE_HEIGHT: u32 = 0x0103_5810;
/// The floats 180 and 64 the closest-triangle search passes as the heights below and above.
const BELOW_PASSED: u32 = 0x0106_b158;
const ABOVE_PASSED: u32 = 0x0101_e6ec;

/// Callees.
const INFO_TO_MESH: u32 = 0x0068_f2e0;
const MAKE_HOLDER: u32 = 0x0046_4fc0;
const HOLDER_ASSIGN: u32 = 0x0042_f4c0;
const HOLDER_RELEASE: u32 = 0x0042_fa40;
const HOLDER_NEW: u32 = 0x0046_4ff0;
const WATER_HEIGHT: u32 = 0x0054_7250;
const CROSS: u32 = 0x0053_d1a0;
const IS_FORMLESS: u32 = 0x0068_f320;
/// The constructors of a navmesh info's members: +0x24 and +0x34 (`0069aee0`), +0x44 (`005e04c0`),
/// and the zero point in the exe's data copied to +0x10 (`011f426c`).
const ORDER_ARRAY_CTOR: u32 = 0x0069_aee0;
const REFERENCE_ARRAY_CTOR: u32 = 0x005e_04c0;
const ZERO_POINT: u32 = 0x011f_426c;
const CELL_WORLD_SPACE: u32 = 0x0048_39c0;
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const MAP_LOOKUP: u32 = 0x0085_3130;
const IS_INTERIOR: u32 = 0x0042_5fd0;
const INTERIOR_INFO: u32 = 0x006b_78b0;
const CELL_Y: u32 = 0x0054_4c60;
const CELL_X: u32 = 0x0054_4c30;
const CELL_KEY: u32 = 0x0058_7410;
const KEY_HASH: u32 = 0x0046_4f30;
const PATHING_INFO_MAP: u32 = 0x0045_af00;
/// The pathing singleton's address.
const PATHING: u32 = 0x011d_ea10;
/// The type descriptors of the dynamic cast to a world space.
const CAST_FROM: u32 = 0x0118_3028;
const CAST_TO: u32 = 0x0118_3fd0;

/// No triangle.
pub const NO_TRIANGLE: u16 = 0xffff;

// Typed from 005582f0
/// `NavMesh::GetTriangle` (Xbox PDB, `thiscall(mesh, index)`).
pub fn triangle(e: &mut Engine, this: Ptr<NavMesh>, index: u16) -> Ptr<NavMeshTriangle> {
    typed_call!(
        FAMILY,
        0x0055_8dd0,
        triangle_at(e, this.at(NavMesh::triangles), u32::from(index))
    )
}

// Typed from 00558dd0
/// Triangle `index` of a triangle array (`thiscall(array, index)`): 0x10 bytes each, unchecked.
pub fn triangle_at(e: &mut Engine, this: Ptr<SimpleArray>, index: u32) -> Ptr<NavMeshTriangle> {
    Ptr::new(e.get(this, SimpleArray::data)).index(index, 0x10)
}

// Typed from 005582d0
/// `NavMeshTriangle::GetVertex` (`thiscall(triangle, index)`).
pub fn vertex(e: &mut Engine, this: Ptr<NavMeshTriangle>, index: u32) -> u16 {
    e.get(this, vertex_field(index))
}

// Typed from 00695370
pub fn edge_info_count(e: &mut Engine, mesh: Ptr<NavMesh>) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, mesh.at(NavMesh::edge_infos))
    )
}

// Typed from 00695390
pub fn fill_bytes(e: &mut Engine, dest: Ptr, value: i32, size: u32) -> Ptr {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(e, dest, value, size)
    )
}

// Typed from 00558200
/// `NavMesh::GetTriangleCount` (`thiscall(mesh)`): the triangle array's count.
pub fn triangle_count(e: &mut Engine, this: Ptr<NavMesh>) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, this.at(NavMesh::triangles))
    )
}

/// Vertex `index` of triangle `t` of `mesh`, as a pointer to its point.
#[inline(always)]
fn corner(
    e: &mut Engine,
    mesh: Ptr<NavMesh>,
    t: Ptr<NavMeshTriangle>,
    index: u32,
) -> Ptr<NiPoint3> {
    let v = typed_call!(FAMILY, 0x0055_82d0, vertex(e, t, index));
    // The translations reach the vertex point `0068f0a0` by address (their `corner_pointer` lives
    // in another file), so this calls it by address too.
    typed_call!(FAMILY, 0x0068_f0a0, vertex_point(e, mesh, v))
}

// Typed from 00558220
/// `NavMesh::GetCenter` (`thiscall(mesh, out, triangle)`): the first corner copied, the other two
/// added (`0063c8a0`), the sum scaled by the float 1/3 (`00439180`), copied to `out`.
pub fn center(e: &mut Engine, this: Ptr<NavMesh>, out: Ptr<NiPoint3>, index: u16) -> Ptr<NiPoint3> {
    let t = typed_call!(FAMILY, 0x0055_82f0, triangle(e, this, index));
    e.with_stack(0xc, |e, sum| {
        let sum = sum.cast::<NiPoint3>();
        let first = corner(e, this, t, 0);
        copy_point(e, first, sum);
        for i in 1..3 {
            let p = corner(e, this, t, i);
            typed_call!(FAMILY, 0x0063_c8a0, super::point::add_to(e, sum, p));
        }
        let third = float_global(e, ONE_THIRD);
        typed_call!(FAMILY, 0x0043_9180, super::point::scale_by(e, sum, third));
        copy_point(e, sum, out);
    });
    out
}

// Typed from 0068f0a0
/// The point of vertex `index` (`thiscall(mesh, index)`): entry `index` of the vertex array.
pub fn vertex_point(e: &mut Engine, this: Ptr<NavMesh>, index: u16) -> Ptr<NiPoint3> {
    let p = typed_call!(
        FAMILY,
        0x006a_1440,
        entry_12(e, this.at(NavMesh::vertices), u32::from(index))
    );
    Ptr::new(p)
}

// Typed from 006a1440
/// Entry `index` of an array of 0xc-byte entries (`thiscall(array, index)`), unchecked.
pub fn entry_12(e: &mut Engine, this: Ptr<SimpleArray>, index: u32) -> u32 {
    index
        .wrapping_mul(0xc)
        .wrapping_add(e.get(this, SimpleArray::data))
}

// Typed from 006a7af0
/// The same entry through [`entry_12`] (`thiscall(array, index)`).
pub fn entry_12_of(e: &mut Engine, this: Ptr<SimpleArray>, index: u32) -> u32 {
    typed_call!(FAMILY, 0x006a_1440, entry_12(e, this, index))
}

// Typed from 00691140
/// `NavMeshTriangle::GetFlag` (`thiscall(triangle, mask)`): whether any bit of `mask` is set.
pub fn has_flags(e: &mut Engine, this: Ptr<NavMeshTriangle>, mask: u32) -> bool {
    mask & e.get(this, NavMeshTriangle::flags) != 0
}

// Typed from 006bcfe0
/// Record the triangle and its side in the first unoccupied slot.
pub fn add_edge_triangle(e: &mut Engine, edge: Ptr<CutterEdge>, triangle: u16, side: u16) {
    let (triangle_field, side_field) = if e.get(edge, CutterEdge::triangle_0) == u16::MAX {
        (CutterEdge::triangle_0, CutterEdge::side_0)
    } else if e.get(edge, CutterEdge::triangle_1) == u16::MAX {
        (CutterEdge::triangle_1, CutterEdge::side_1)
    } else {
        return;
    };
    e.set(edge, triangle_field, triangle);
    e.set(edge, side_field, side);
}

// Typed from 0068f1d0
/// Whether edge `edge` leads to another mesh (`thiscall(triangle, edge)`): flag bit `edge`, the shift
/// count taken mod 32 as `SHL` takes it.
pub fn edge_flag(e: &mut Engine, this: Ptr<NavMeshTriangle>, edge: u32) -> bool {
    (1u32 << (edge & 31)) & e.get(this, NavMeshTriangle::flags) != 0
}

// Typed from 00693b70
/// Flag 0x40 (`thiscall(triangle)`).
pub fn flag_40(e: &mut Engine, this: Ptr<NavMeshTriangle>) -> bool {
    e.get(this, NavMeshTriangle::flags) & 0x40 != 0
}

// Typed from 00693b90
/// Flag 0x10 (`thiscall(triangle)`), through [`has_flags`].
pub fn flag_10(e: &mut Engine, this: Ptr<NavMeshTriangle>) -> bool {
    typed_call!(FAMILY, 0x0069_1140, has_flags(e, this, 0x10))
}

// Typed from 006a5ec0
/// Flag 0x200 (`thiscall(triangle)`), through [`has_flags`].
pub fn flag_200(e: &mut Engine, this: Ptr<NavMeshTriangle>) -> bool {
    typed_call!(FAMILY, 0x0069_1140, has_flags(e, this, 0x200))
}

// Typed from 0068f200
/// Whether edge `edge` links to a triangle (`thiscall(triangle, edge)`).
pub fn has_link(e: &mut Engine, this: Ptr<NavMeshTriangle>, edge: i32) -> bool {
    e.get(this, link_field(edge as u32)) != NO_TRIANGLE
}

// Typed from 0068f2c0
/// The triangle edge `edge` links to (`thiscall(triangle, edge)`).
pub fn link(e: &mut Engine, this: Ptr<NavMeshTriangle>, edge: i32) -> u16 {
    e.get(this, link_field(edge as u32))
}

// Typed from 0068f230
/// `NavMesh::GetEdgeExtraInfo` (Xbox PDB, `thiscall(mesh, triangle, edge)`): for an edge to another
/// mesh with a link, the edge-information entry the link indexes; else null. The triangle is looked up
/// again for each read, as the exe does.
pub fn edge_info(e: &mut Engine, this: Ptr<NavMesh>, index: u16, edge: i32) -> u32 {
    let triangles = this.at(NavMesh::triangles);
    let t = typed_call!(
        FAMILY,
        0x0055_8dd0,
        triangle_at(e, triangles, u32::from(index))
    );
    if !edge_flag(e, t, edge as u32) {
        return 0;
    }
    let t = typed_call!(
        FAMILY,
        0x0055_8dd0,
        triangle_at(e, triangles, u32::from(index))
    );
    if link(e, t, edge) == NO_TRIANGLE {
        return 0;
    }
    let t = typed_call!(
        FAMILY,
        0x0055_8dd0,
        triangle_at(e, triangles, u32::from(index))
    );
    let l = link(e, t, edge);
    typed_call!(
        FAMILY,
        0x006a_1440,
        entry_12(e, this.at(NavMesh::edge_infos), u32::from(l))
    )
}

// Typed from 00693d30
/// `NavMesh::GetExtraEdgeInfo` (`thiscall(mesh, index)`): entry `index` of the edge information.
pub fn edge_info_at(e: &mut Engine, this: Ptr<NavMesh>, index: u16) -> u32 {
    typed_call!(
        FAMILY,
        0x006a_1440,
        entry_12(e, this.at(NavMesh::edge_infos), u32::from(index))
    )
}

// Typed from 0068efb0
/// The mesh's navmesh info (`thiscall(mesh)`).
pub fn info(e: &mut Engine, this: Ptr<NavMesh>) -> u32 {
    e.get(this, NavMesh::info)
}

// Typed from 0068f460
/// `NavMesh::GetMatchingEdge` (Xbox PDB, `thiscall(mesh, triangle, edge, out mesh, out triangle, out
/// edge)`): the triangle and edge on the other side of an edge. Within the mesh: the linked triangle
/// and its first edge, not leading out, that links back. Across meshes: the edge information's mesh
/// (`0068f2e0` resolves its info), its triangle, and that triangle's first outgoing edge whose
/// information names this mesh's info and this triangle. False for a triangle out of range, an edge
/// without a link or a match.
pub fn matching_edge(
    e: &mut Engine,
    this: Ptr<NavMesh>,
    index: u16,
    edge: i32,
    out_mesh: Ptr,
    out_triangle: Ptr,
    out_edge: Ptr,
) -> bool {
    if u32::from(index) >= typed_call!(FAMILY, 0x0055_8200, triangle_count(e, this)) {
        return false;
    }
    let t = typed_call!(FAMILY, 0x0055_82f0, triangle(e, this, index));
    // The triangle's edge helpers the translation plain-calls (`fn_0068f200` and friends), so
    // plain Rust calls here too: a logged call would be one the translation never makes.
    if !has_link(e, t, edge) {
        return false;
    }
    if !edge_flag(e, t, edge as u32) {
        // Within the mesh: the out triangle is written, then read back.
        e.mem.set_u32(out_mesh.addr(), this.addr());
        let l = link(e, t, edge);
        e.mem.set_u16(out_triangle.addr(), l);
        let other = e.mem.u16(out_triangle.addr());
        let t2 = typed_call!(FAMILY, 0x0055_82f0, triangle(e, this, other));
        let mut i: i32 = 0;
        while i < 3 {
            if !edge_flag(e, t2, i as u32) && link(e, t2, i) == index {
                break;
            }
            i += 1;
        }
        if i >= 3 {
            return false;
        }
        e.mem.set_u32(out_edge.addr(), i as u32);
        return true;
    }
    let x = Ptr::<EdgeInfo>::new(edge_info(e, this, index, edge));
    if e.get(x, EdgeInfo::info) == 0 {
        return false;
    }
    e.with_stack(4, |e, mesh_slot| {
        let info_word = e.get(x, EdgeInfo::info);
        if e.call(INFO_TO_MESH, &args![info_word, mesh_slot]).u8() == 0 {
            return false;
        }
        let other = e.get(x, EdgeInfo::triangle);
        let mesh = Ptr::<NavMesh>::new(e.mem.u32(mesh_slot.addr()));
        if u32::from(other) >= typed_call!(FAMILY, 0x0055_8200, triangle_count(e, mesh)) {
            return false;
        }
        let t2 = typed_call!(FAMILY, 0x0055_82f0, triangle(e, mesh, other));
        let mut i: i32 = 0;
        while i < 3 {
            if edge_flag(e, t2, i as u32) {
                let mesh = Ptr::<NavMesh>::new(e.mem.u32(mesh_slot.addr()));
                let x2 = edge_info(e, mesh, other, i);
                if x2 != 0 {
                    let x2 = Ptr::<EdgeInfo>::new(x2);
                    let own = info(e, this);
                    if e.get(x2, EdgeInfo::info) == own && e.get(x2, EdgeInfo::triangle) == index {
                        break;
                    }
                }
            }
            i += 1;
        }
        if i == 3 {
            return false;
        }
        let mesh = e.mem.u32(mesh_slot.addr());
        e.mem.set_u32(out_mesh.addr(), mesh);
        e.mem.set_u16(out_triangle.addr(), other);
        e.mem.set_u32(out_edge.addr(), i as u32);
        true
    })
}

// Typed from 0068f670
/// `NavMesh::GetMatchingEdge` (`thiscall(mesh, edge, out)`): [`matching_edge`] of an edge reference,
/// into the reference at `out`.
pub fn matching_edge_of(e: &mut Engine, this: Ptr<NavMesh>, edge: Ptr<MeshEdge>, out: Ptr) -> bool {
    let index = e.get(edge, MeshEdge::triangle);
    let which = e.get(edge, MeshEdge::extra) as i32;
    // The translation plain-calls the overload (`nav_mesh_get_matching_edge_ov3`), so this
    // goes as a plain Rust call too: an `e.call` here would log a call the translation never makes.
    matching_edge(e, this, index, which, out, out.byte_add(4), out.byte_add(8))
}

// Typed from 0068f3b0
/// `NavMesh::GetMatchingEdge` (`thiscall(mesh, triangle, edge, out holder, out triangle, out edge)`):
/// [`matching_edge`] with the mesh handed out in a counted holder (`00464fc0` makes a temporary one,
/// `0042f4c0` assigns it, `0042fa40` releases the temporary).
pub fn matching_edge_held(
    e: &mut Engine,
    this: Ptr<NavMesh>,
    index: u16,
    edge: i32,
    out_holder: Ptr,
    out_triangle: Ptr,
    out_edge: Ptr,
) -> bool {
    e.with_stack(4, |e, mesh_slot| {
        e.mem.set_u32(mesh_slot.addr(), 0);
        // Plain call as in the translation's `nav_mesh_get_matching_edge_ov3` call.
        if !matching_edge(e, this, index, edge, mesh_slot, out_triangle, out_edge) {
            return false;
        }
        let mesh = e.mem.u32(mesh_slot.addr());
        e.with_stack(8, |e, temporary| {
            let held = e.call(MAKE_HOLDER, &args![temporary, mesh]).u32();
            e.call(HOLDER_ASSIGN, &args![out_holder, held]);
            e.call(HOLDER_RELEASE, &args![temporary]);
        });
        true
    })
}

// Typed from 0068f0c0
/// The points of an edge (`thiscall(mesh, triangle, edge, first, second)`): its vertex and the next
/// one (`(edge + 1) % 3`, a signed remainder), each point copied as words.
pub fn edge_points(
    e: &mut Engine,
    this: Ptr<NavMesh>,
    index: u16,
    edge: i32,
    first: Ptr<NiPoint3>,
    second: Ptr<NiPoint3>,
) -> bool {
    let t = typed_call!(FAMILY, 0x0055_82f0, triangle(e, this, index));
    let a = typed_call!(FAMILY, 0x0055_82d0, vertex(e, t, edge as u32));
    let next = edge.wrapping_add(1) % 3;
    let t = typed_call!(FAMILY, 0x0055_82f0, triangle(e, this, index));
    let b = typed_call!(FAMILY, 0x0055_82d0, vertex(e, t, next as u32));
    let p = vertex_point(e, this, a);
    copy_point(e, p, first);
    let p = vertex_point(e, this, b);
    copy_point(e, p, second);
    true
}

// Typed from 0068efd0
/// An edge's two vertices (`thiscall(mesh, out, triangle, edge)`): one word, the edge's vertex in the
/// low half and the next one's in the high half.
pub fn edge(e: &mut Engine, this: Ptr<NavMesh>, out: Ptr, index: u16, which: i32) -> Ptr {
    let t = typed_call!(FAMILY, 0x0055_82f0, triangle(e, this, index));
    let a = typed_call!(FAMILY, 0x0055_82d0, vertex(e, t, which as u32));
    let next = which.wrapping_add(1) % 3;
    let t = typed_call!(FAMILY, 0x0055_82f0, triangle(e, this, index));
    let b = typed_call!(FAMILY, 0x0055_82d0, vertex(e, t, next as u32));
    e.mem
        .set_u32(out.addr(), u32::from(a) | (u32::from(b) << 16));
    out
}

// Typed from 0068f040
/// `NavMesh::GetEdgeVertices` (`thiscall(mesh, out, triangle, edge)`): the points of the edge's two
/// vertices ([`edge`]), as two pointers at `out`.
pub fn edge_vertices(e: &mut Engine, this: Ptr<NavMesh>, out: Ptr, index: u16, which: i32) -> Ptr {
    e.with_stack(4, |e, pair| {
        edge(e, this, pair, index, which);
        let a = e.mem.u16(pair.addr());
        let pa = vertex_point(e, this, a);
        let b = e.mem.u16(pair.addr() + 2);
        let pb = vertex_point(e, this, b);
        e.mem.set_u32(out.addr(), pa.addr());
        e.mem.set_u32(out.addr() + 4, pb.addr());
    });
    out
}

/// `(a - o) x (b - o)` in x and y: `(a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x)`
/// (`FLD a.x; FSUB o.x; FLD b.y; FSUB o.y; FMULP; FLD a.y; FSUB o.y; FLD b.x; FSUB o.x; FMULP;
/// FSUBP`), in `R`.
#[inline(always)]
pub(crate) fn cross_2d<R: Real>(a: [R; 2], b: [R; 2], o: [R; 2]) -> R {
    (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
}

/// A point's x and y as `R`.
#[inline(always)]
pub(crate) fn xy<R: Real>(e: &Engine, p: Ptr<NiPoint3>) -> [R; 2] {
    [get(e, p, NiPoint3::x), get(e, p, NiPoint3::y)]
}

/// [`cross_2d`] of three points at the running thread's precision ([`Real`]), stored to a float.
#[inline(always)]
pub(crate) fn side(e: &Engine, a: Ptr<NiPoint3>, b: Ptr<NiPoint3>, o: Ptr<NiPoint3>) -> f32 {
    if float_precision() {
        cross_2d::<f32>(xy(e, a), xy(e, b), xy(e, o))
    } else {
        float(cross_2d::<f64>(xy(e, a), xy(e, b), xy(e, o)))
    }
}

/// `FLD p; FMUL q; FCOMP 0.0`: whether the product of two floats is not above zero (false for a NaN).
/// The product of two floats is exact in a `double`, and its sign and whether it is zero survive
/// the exe's rounding at either precision (the x87's exponent never underflows it), so the test
/// takes it in `f64` on every thread.
#[inline(always)]
pub(crate) fn product_not_above_zero(p: f32, q: f32) -> bool {
    f64::from(p) * f64::from(q) <= 0.0
}

/// The same with the product below zero (false for a NaN).
#[inline(always)]
pub(crate) fn product_below_zero(p: f32, q: f32) -> bool {
    f64::from(p) * f64::from(q) < 0.0
}

/// The barycentric height test the triangle height and `006b9cf0` share: with the corners `a`, `b`,
/// `c` and the point `p`, false when the triangle is flat in x and y (an ordered zero) or a weight is
/// below zero; else the height `w0 * a.z + w1 * b.z + w2 * c.z` goes to `store`, which returns the
/// difference to test, and that has to lie in `[-below, above]` (a NaN passes). The determinant,
/// weights and height in `R` (the running thread's precision, [`Real`]); the differences and the
/// inverse, one operation each, in plain `f32`.
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-aware as the exe: an unordered comparison takes its branch.
pub(crate) fn barycentric(
    e: &mut Engine,
    corners: [Ptr<NiPoint3>; 3],
    p: Ptr<NiPoint3>,
    above: f32,
    below: f32,
    store: impl FnOnce(&mut Engine, f32) -> f32,
) -> bool {
    let height = if float_precision() {
        barycentric_height::<f32>(e, corners, p)
    } else {
        barycentric_height::<f64>(e, corners, p)
    };
    let Some(height) = height else {
        return false;
    };
    let difference = store(e, height);
    // FLD difference; FLD above; FCOMPP; TEST AH,5; JP: on when above is below the difference.
    if above < difference {
        return false;
    }
    // FLD below; FCHS; FLD difference; FCOMPP: off when the difference is below -below.
    !(difference < -below)
}

/// [`barycentric`]'s height in `R`, stored to a float; `None` for a flat triangle or a negative
/// weight.
#[inline(always)]
fn barycentric_height<R: Real>(
    e: &Engine,
    corners: [Ptr<NiPoint3>; 3],
    p: Ptr<NiPoint3>,
) -> Option<f32> {
    let [a, b, c] = corners;
    // `(b - a) x (c - a)` with the second product's factors the other way round, `(c.x - a.x) *
    // (b.y - a.y)`, as the exe loads them.
    let (pb, pc, pa) = (xy::<R>(e, b), xy::<R>(e, c), xy::<R>(e, a));
    let det = float((pb[0] - pa[0]) * (pc[1] - pa[1]) - (pc[0] - pa[0]) * (pb[1] - pa[1]));
    // FCOMP 0.0; TEST AH,0x44; JP: off on an ordered zero.
    if det == 0.0 {
        return None;
    }
    let sub = |q: Ptr<NiPoint3>, f| e.get(q, f) - e.get(p, f);
    let bx = sub(b, NiPoint3::x);
    let cx = sub(c, NiPoint3::x);
    let by = sub(b, NiPoint3::y);
    let cy = sub(c, NiPoint3::y);
    let inverse: R = real(1.0 / det);
    let weight = |u: f32, v: f32, s: f32, t: f32| {
        float((real::<R>(u) * real(v) - real::<R>(s) * real(t)) * inverse)
    };
    // FCOMP 0.0; TEST AH,5; JP: off when below zero.
    let w0 = weight(bx, cy, cx, by);
    if w0 < 0.0 {
        return None;
    }
    let ax = sub(a, NiPoint3::x);
    let ay = sub(a, NiPoint3::y);
    let w1 = weight(cx, ay, ax, cy);
    if w1 < 0.0 {
        return None;
    }
    let w2 = weight(ax, by, bx, ay);
    if w2 < 0.0 {
        return None;
    }
    let z0 = real::<R>(w0) * get(e, a, NiPoint3::z);
    let z1 = real::<R>(w1) * get(e, b, NiPoint3::z);
    let z2 = real::<R>(w2) * get(e, c, NiPoint3::z);
    Some(float(z0 + z1 + z2))
}

// Typed from 00697980
/// `NavMesh::ComputeTriangleZForLocation` (Xbox PDB, `thiscall(mesh, triangle, point, above, below,
/// out)`): the triangle's height under the point, stored to `out` (also when the difference is out of
/// range), and whether `point.z - height` lies in `[-below, above]`.
pub fn triangle_z(
    e: &mut Engine,
    this: Ptr<NavMesh>,
    index: u16,
    point: Ptr<NiPoint3>,
    above: f32,
    below: f32,
    out: Ptr,
) -> bool {
    let t = typed_call!(FAMILY, 0x0055_82f0, triangle(e, this, index));
    let corners = [
        corner(e, this, t, 0),
        corner(e, this, t, 1),
        corner(e, this, t, 2),
    ];
    let out = out.cast::<Point2>();
    barycentric(e, corners, point, above, below, |e, height| {
        e.set(out, Point2::x, height);
        e.get(point, NiPoint3::z) - e.get(out, Point2::x)
    })
}

/// Copies the first two floats of a point (the exe passes them through the x87 stack, `FLD`/`FSTP`),
/// as the vertex arrays of the edge searches hold them.
#[inline(always)]
fn store_xy(e: &mut Engine, from: Ptr<NiPoint3>, to: Ptr<Point2>) {
    let x = e.get(from, NiPoint3::x);
    e.set(to, Point2::x, x);
    let y = e.get(from, NiPoint3::y);
    e.set(to, Point2::y, y);
}

// Typed from 00698060
/// The edge of a triangle a segment crosses (`thiscall(mesh, triangle, skip, start, end, out)`): the
/// corners' x and y kept as floats (8 bytes each; the exe's vector constructor `00401050` runs `ReturnThis` over them, which does
/// nothing, and is left out), then the
/// first edge but `skip` that `006b9e90` finds crossing; -1 when none does.
pub fn triangle_edge(
    e: &mut Engine,
    this: Ptr<NavMesh>,
    index: u16,
    skip: i32,
    start: Ptr<Point2>,
    end: Ptr<Point2>,
    out: Ptr<Point2>,
) -> i32 {
    // The exe copies each corner to a point local first, as words; read from the corner itself here.
    e.with_stack(0x18, |e, locals| {
        let corners = locals.cast::<Point2>();
        for i in 0..3u32 {
            let t = typed_call!(FAMILY, 0x0055_82f0, triangle(e, this, index));
            let p = corner(e, this, t, i);
            store_xy(e, p, corners.index(i, 8));
        }
        for j in 0..3i32 {
            if j == skip {
                continue;
            }
            let k = if j + 1 == 3 { 0 } else { j + 1 };
            let (pj, pk) = (corners.index(j as u32, 8), corners.index(k as u32, 8));
            if typed_call!(
                FAMILY,
                0x006b_9e90,
                super::pov::crossing(e, pj, pk, start, end, out)
            ) {
                return j;
            }
        }
        -1
    })
}

// Typed from 00698320
/// `NavMesh::FindCrossedEdge` (Xbox PDB, `thiscall(mesh, triangle, skip, start, end)`): the first edge
/// but `skip` that the segment from `start` to `end` crosses, with neither end exactly on it; -1 when
/// none does. The corners are copied as words (the exe's vector constructor over them runs `ReturnThis`, which does nothing, and is left out); each side test is a 2D cross product stored to a float.
pub fn crossed_edge(
    e: &mut Engine,
    this: Ptr<NavMesh>,
    index: u16,
    skip: i32,
    start: Ptr<Point2>,
    end: Ptr<Point2>,
) -> i32 {
    e.with_stack(0x24, |e, corners| {
        let corners = corners.cast::<NiPoint3>();
        let t = typed_call!(FAMILY, 0x0055_82f0, triangle(e, this, index));
        for i in 0..3u32 {
            let p = corner(e, this, t, i);
            copy_point(e, p, corners.index(i, 0xc));
        }
        let (start, end) = (start.cast::<NiPoint3>(), end.cast::<NiPoint3>());
        for i in 0..3i32 {
            if i == skip {
                continue;
            }
            let k = if i + 1 == 3 { 0 } else { i + 1 };
            let vi = corners.index(i as u32, 0xc);
            let vk = corners.index(k as u32, 0xc);
            let side_end = side(e, vi, vk, end);
            let side_start = side(e, vi, vk, start);
            // (start - vi) x (end - vi) and (start - vk) x (end - vk): the corner is the operand.
            let across_i = side(e, start, end, vi);
            let across_k = side(e, start, end, vk);
            // FCOMP 0.0; TEST AH,0x41; JP: the next edge when a product is above zero or unordered.
            if !product_not_above_zero(side_end, side_start) {
                continue;
            }
            if !product_not_above_zero(across_i, across_k) {
                continue;
            }
            // An ordered zero on either side: the next edge.
            if side_end == 0.0 || across_k == 0.0 {
                continue;
            }
            return i;
        }
        -1
    })
}

/// A word slot on the guest stack read as a float.
#[inline(always)]
fn local_float(e: &Engine, slot: Ptr) -> f32 {
    e.get(slot.cast::<Point2>(), Point2::x)
}

// Typed from 00696a50
/// `NavMesh::FindTriangleForLocation` (Xbox PDB, `thiscall(mesh, point, callback)`): among the
/// triangles of the point's grid cell, not flagged 0x20, whose height `00697810` finds: a height
/// difference below 40 at once, else the smallest one; differences below -180 count only when the point
/// is under the water's height plus 50 (`00547250`), and those above 64 never. `0xffff` for none.
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-aware as the exe: an unordered comparison takes its branch.
pub fn triangle_for(
    e: &mut Engine,
    this: Ptr<NavMesh>,
    point: Ptr<NiPoint3>,
    callback: u32,
) -> u16 {
    e.with_stack(0xc, |e, locals| {
        let (list_slot, water, height) = (locals, locals.byte_add(4), locals.byte_add(8));
        e.mem.set_u32(list_slot.addr(), 0);
        typed_call!(
            FAMILY,
            0x0069_d370,
            grid_cell_at(e, this.at(NavMesh::grid), point, list_slot)
        );
        let mut best = NO_TRIANGLE;
        let list = e.mem.u32(list_slot.addr());
        if list == 0 {
            return NO_TRIANGLE;
        }
        let count = typed_call!(
            leaf::FAMILY,
            0x0044_ddc0,
            leaf::word_at_8(e, Ptr::<()>::new(list))
        );
        let mut smallest = float_global(e, FLOAT_MAX);
        let lowest = float_global(e, FLOAT_LOWEST);
        e.set(water.cast::<Point2>(), Point2::x, lowest);
        let mesh_water = e.get(this, NavMesh::water);
        if mesh_water != 0 {
            e.call(WATER_HEIGHT, &args![mesh_water, point, water]);
        }
        // The water's height plus the double 50, stored: one operation, so the sum taken as a double
        // and rounded once is the exe's float on every thread.
        let limit = to_float(f64::from(local_float(e, water)) + double_global(e, ABOVE_WATER));
        // FLD limit; FLD point.z; FCOMPP: set when z is below the limit.
        let under = e.get(point, NiPoint3::z) < limit;
        let mut i = 0u32;
        while i < count {
            let entry = typed_call!(
                FAMILY,
                0x0069_dec0,
                super::search::list_element(e, Ptr::new(list), i)
            );
            let t_index = e.mem.u16(entry);
            i += 1;
            let t = typed_call!(
                FAMILY,
                0x0055_8dd0,
                triangle_at(e, this.at(NavMesh::triangles), u32::from(t_index))
            );
            if typed_call!(FAMILY, 0x0069_1140, has_flags(e, t, 0x20)) {
                continue;
            }
            if !typed_call!(
                FAMILY,
                0x0069_7810,
                super::navmesh_util_query::fn_00697810(
                    e,
                    this,
                    t_index,
                    point.cast(),
                    height,
                    Ptr::new(callback)
                )
            ) {
                continue;
            }
            // FCOMP m64; TEST AH,5: below -180 (only above the water); FCOMP m64; TEST AH,0x41:
            // above 64.
            let d = f64::from(local_float(e, height));
            if !under && d < double_global(e, LOWEST_HEIGHT) {
                continue;
            }
            if f64::from(local_float(e, height)) > double_global(e, HIGHEST_HEIGHT) {
                continue;
            }
            let h = local_float(e, height);
            let a = typed_call!(FAMILY, 0x0040_8840, super::point::abs(e, h));
            e.set(height.cast::<Point2>(), Point2::x, a);
            // FLD a; FLD smallest; FCOMPP; TEST AH,0x41; JNZ: on only when the smallest is above.
            if !(smallest > a) {
                continue;
            }
            if f64::from(a) < double_global(e, CLOSE_HEIGHT) {
                return t_index;
            }
            best = t_index;
            smallest = a;
        }
        best
    })
}

// Typed from 00696cf0
/// `NavMesh::FindClosestTriangleForLocation` (Xbox PDB, `thiscall(mesh, point, out triangle, out
/// exact)`): over the point's grid cell, or every triangle when the point has no cell, the first
/// triangle whose height `00697730` finds (180 below, 64 above) within 40, else the one with the
/// smallest height difference (exact), else the one whose centre is nearest (not exact).
pub fn closest_triangle(
    e: &mut Engine,
    this: Ptr<NavMesh>,
    point: Ptr<NiPoint3>,
    out_triangle: Ptr,
    out_exact: Ptr,
) -> bool {
    e.with_stack(4, |e, list_slot| {
        let mut nearest = float_global(e, FLOAT_MAX);
        let mut nearest_index = NO_TRIANGLE;
        let mut found = NO_TRIANGLE;
        e.mem.set_u32(list_slot.addr(), 0);
        typed_call!(
            FAMILY,
            0x0069_d370,
            grid_cell_at(e, this.at(NavMesh::grid), point, list_slot)
        );
        let list = e.mem.u32(list_slot.addr());
        let close = double_global(e, CLOSE_HEIGHT);
        // One candidate: 0 to go on, 1 when the search ends with it exact.
        let mut candidate = |e: &mut Engine, t_index: u16, smallest: &mut f32| -> bool {
            // Each candidate's height, difference and centre in a frame of their own (as the
            // translation keeps them; the exe reuses one set of locals).
            e.with_stack(0x20, |e, scratch| {
                let height = scratch;
                let difference = scratch.byte_add(4).cast::<NiPoint3>();
                let center_out = scratch.byte_add(0x10).cast::<NiPoint3>();
                let below = float_global(e, BELOW_PASSED);
                let above = float_global(e, ABOVE_PASSED);
                let hit = typed_call!(
                    FAMILY,
                    0x0069_7730,
                    super::navmesh_util_query::fn_00697730(
                        e,
                        this,
                        t_index,
                        point.cast(),
                        height,
                        below,
                        above
                    )
                );
                if hit {
                    let h = local_float(e, height);
                    let a = typed_call!(FAMILY, 0x0040_8840, super::point::abs(e, h));
                    e.set(height.cast::<Point2>(), Point2::x, a);
                    // FCOMPP; TEST AH,0x41: on when the smallest is above.
                    if *smallest > a {
                        if f64::from(a) < close {
                            e.mem.set_u16(out_triangle.addr(), t_index);
                            e.mem.set_u8(out_exact.addr(), 1);
                            return true;
                        }
                        found = t_index;
                        *smallest = a;
                    }
                } else {
                    let c = typed_call!(FAMILY, 0x0055_8220, center(e, this, center_out, t_index));
                    let d = typed_call!(
                        FAMILY,
                        0x0043_9ef0,
                        super::point::subtract(e, c, difference, point)
                    );
                    let squared =
                        typed_call!(FAMILY, 0x004a_7290, super::point::length_squared(e, d));
                    if nearest > squared {
                        nearest_index = t_index;
                        nearest = squared;
                    }
                }
                false
            })
        };
        if list != 0 {
            let count = typed_call!(
                leaf::FAMILY,
                0x0044_ddc0,
                leaf::word_at_8(e, Ptr::<()>::new(list))
            );
            let mut smallest = float_global(e, FLOAT_MAX);
            for i in 0..count {
                let entry = typed_call!(
                    FAMILY,
                    0x0069_dec0,
                    super::search::list_element(e, Ptr::new(list), i)
                );
                let t_index = e.mem.u16(entry);
                let t = typed_call!(
                    FAMILY,
                    0x0055_8dd0,
                    triangle_at(e, this.at(NavMesh::triangles), u32::from(t_index))
                );
                if typed_call!(FAMILY, 0x0069_1140, has_flags(e, t, 0x20)) {
                    continue;
                }
                if candidate(e, t_index, &mut smallest) {
                    return true;
                }
            }
        } else {
            let count = typed_call!(
                leaf::FAMILY,
                0x0044_ddc0,
                leaf::word_at_8(e, this.at(NavMesh::triangles))
            );
            let mut smallest = float_global(e, FLOAT_MAX);
            for i in 0..count {
                #[allow(clippy::cast_possible_truncation)]
                let t_index = i as u16;
                if candidate(e, t_index, &mut smallest) {
                    return true;
                }
            }
        }
        if found != NO_TRIANGLE {
            e.mem.set_u16(out_triangle.addr(), found);
            e.mem.set_u8(out_exact.addr(), 1);
            return true;
        }
        e.mem.set_u16(out_triangle.addr(), nearest_index);
        e.mem.set_u8(out_exact.addr(), 0);
        nearest_index != NO_TRIANGLE
    })
}

// Typed from 006969e0
/// The grid cells a box covers (`thiscall(mesh, min, max)`), through `00696a10`; always true.
pub fn grid_range(e: &mut Engine, this: Ptr<NavMesh>, min: Ptr, max: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x0069_6a10,
        super::navmesh_misc::grid_bounds_copy(e, this.at(NavMesh::grid), min, max)
    );
    true
}

// Typed from 006967c0
/// The grid cell at column `x`, row `y` (`thiscall(grid, x, y)`), unchecked.
pub fn grid_cell(e: &mut Engine, this: Ptr<NavMeshGrid>, x: u32, y: u32) -> u32 {
    let cell = y
        .wrapping_mul(e.get(this, NavMeshGrid::side))
        .wrapping_add(x);
    (cell << 4).wrapping_add(e.get(this, NavMeshGrid::cells))
}

/// `00406ce0` (the C runtime's `floor` of the float, stored to a float, in `ST0`) and `FISTP qword`
/// under truncation: the low word. Kept a call: the C runtime's `floor` saves and restores the x87
/// control word, the engine's copy of it too, and the grid lookup makes two a search.
fn floor_word(e: &mut Engine, value: f32) -> u32 {
    let down = f64::from(typed_call!(
        crate::crt::FAMILY,
        0x0040_6ce0,
        crate::crt::game_wrappers::floor_float(e, value)
    ));
    low_word(fistp_chop64(down))
}

// Typed from 0069d370
/// `NavMeshGridView::GetTriListAtPosition` (`thiscall(grid, point, out)`): null when the point is
/// outside the grid's box in x or y (a NaN coordinate is inside), else the cell its offset from the
/// box's corner falls in, each index rounded down (`00406ce0`) and kept below the side. The offsets
/// and the quotients are one operation each: plain `f32`.
pub fn grid_cell_at(e: &mut Engine, this: Ptr<NavMeshGrid>, point: Ptr<NiPoint3>, out: Ptr) {
    let px = e.get(point, NiPoint3::x);
    let py = e.get(point, NiPoint3::y);
    // FLD p; FLD min; FCOMPP; TEST AH,0x41; JNZ: outside when the minimum is above; FLD max: outside
    // when the maximum is below.
    let outside = e.get(this, NavMeshGrid::min_x) > px
        || e.get(this, NavMeshGrid::max_x) < px
        || e.get(this, NavMeshGrid::min_y) > py
        || e.get(this, NavMeshGrid::max_y) < py;
    if outside {
        e.mem.set_u32(out.addr(), 0);
        return;
    }
    let dx = px - e.get(this, NavMeshGrid::min_x);
    let dy = py - e.get(this, NavMeshGrid::min_y);
    let fx = dx / e.get(this, NavMeshGrid::cell_x);
    let fy = dy / e.get(this, NavMeshGrid::cell_y);
    let mut ix = floor_word(e, fx);
    let mut iy = floor_word(e, fy);
    let side = e.get(this, NavMeshGrid::side);
    if ix >= side {
        ix = e.get(this, NavMeshGrid::side).wrapping_sub(1);
    }
    if iy >= e.get(this, NavMeshGrid::side) {
        iy = e.get(this, NavMeshGrid::side).wrapping_sub(1);
    }
    let cell = typed_call!(FAMILY, 0x0069_67c0, grid_cell(e, this, ix, iy));
    e.mem.set_u32(out.addr(), cell);
}

// Typed from 006971e0
/// `NavMesh::GetPlaneNormal` (Xbox PDB, `thiscall(mesh, out, triangle)`): the cross product
/// (`0053d1a0`) of the edges from the first corner to the second and to the third.
pub fn plane_normal(
    e: &mut Engine,
    this: Ptr<NavMesh>,
    out: Ptr<NiPoint3>,
    index: u16,
) -> Ptr<NiPoint3> {
    let t = typed_call!(FAMILY, 0x0055_82f0, triangle(e, this, index));
    e.with_stack(0x18, |e, locals| {
        let (first, second) = (
            locals.cast::<NiPoint3>(),
            locals.byte_add(0xc).cast::<NiPoint3>(),
        );
        let a = corner(e, this, t, 0);
        let b = corner(e, this, t, 1);
        typed_call!(FAMILY, 0x0043_9ef0, super::point::subtract(e, b, first, a));
        let a = corner(e, this, t, 0);
        let c = corner(e, this, t, 2);
        typed_call!(FAMILY, 0x0043_9ef0, super::point::subtract(e, c, second, a));
        e.call(CROSS, &args![first, out, second]);
    });
    out
}

// Typed from 006cd5c0
/// `CheckLineOfSightFilterWater::CanCrossEdge` (`thiscall(filter, _, _, _, mesh, triangle, _)`): not for
/// a triangle flagged 0x200, 0x10 when the filter's byte says so, 0x80000000 or 0x1000.
#[allow(clippy::too_many_arguments)]
pub fn water_can_cross(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    mesh: Ptr<NavMesh>,
    index: u16,
    _unused_6: u32,
) -> bool {
    let t = typed_call!(FAMILY, 0x0055_82f0, triangle(e, mesh, index));
    if typed_call!(FAMILY, 0x006a_5ec0, flag_200(e, t)) {
        return false;
    }
    if typed_call!(FAMILY, 0x0069_3b90, flag_10(e, t)) && e.mem.u8(this.addr() + 4) != 0 {
        return false;
    }
    if typed_call!(FAMILY, 0x0069_1140, has_flags(e, t, 0x8000_0000)) {
        return false;
    }
    !typed_call!(FAMILY, 0x0069_1140, has_flags(e, t, 0x1000))
}

// Typed from 006a78d0
/// The triangle a mesh-and-triangle reference names (`thiscall(reference)`).
pub fn referenced_triangle(e: &mut Engine, this: Ptr<MeshEdge>) -> Ptr<NavMeshTriangle> {
    let mesh = Ptr::<NavMesh>::new(e.get(this, MeshEdge::mesh));
    let index = e.get(this, MeshEdge::triangle);
    typed_call!(FAMILY, 0x0055_82f0, triangle(e, mesh, index))
}

// Typed from 0069ad00
/// `NavMeshInfo::ResolveNavMesh` (`thiscall(info, holder)`): false for an info `0068f320` refuses;
/// else its navmesh into the holder (`00690890`), and whether the holder holds one.
pub fn resolve(e: &mut Engine, this: Ptr<NavMeshInfo>, holder: Ptr) -> bool {
    if e.call(IS_FORMLESS, &args![this]).u8() != 0 {
        return false;
    }
    let mesh = e.get(this, NavMeshInfo::navmesh);
    typed_call!(FAMILY, 0x0069_0890, hold(e, holder, mesh));
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder)) != 0
}

// Typed from 00690890
/// A navmesh into a counted holder (`cdecl(holder, mesh)`): a temporary holder of it (`00464ff0`),
/// assigned (`0042f4c0`) and released (`0042fa40`).
pub fn hold(e: &mut Engine, holder: Ptr, mesh: u32) {
    // The exe's frame for the temporary is 8 bytes, as the translation allocates.
    e.with_stack(8, |e, temporary| {
        e.call(HOLDER_NEW, &args![temporary, mesh]);
        e.call(HOLDER_ASSIGN, &args![holder, temporary]);
        e.call(HOLDER_RELEASE, &args![temporary]);
    });
}

// Typed from 006b46a0
/// A navmesh info's constructor (`thiscall(this) -> this`): `006815c0` on the point at +0x10, the
/// order arrays at +0x24 and +0x34 and the reference array at +0x44 constructed, then the vtable, cell
/// id, +8 and world space cleared, `0xDEADDEAD` at +0xc, the zero point of `011f426c` copied to
/// +0x10, +0x58 and +0x54 cleared, 0.0 at +0x20.
pub fn info_new(e: &mut Engine, this: Ptr<NavMeshInfo>) -> Ptr<NavMeshInfo> {
    let base = this.addr();
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base + 0x10));
    e.call(ORDER_ARRAY_CTOR, &args![base + 0x24]);
    e.call(ORDER_ARRAY_CTOR, &args![base + 0x34]);
    e.call(REFERENCE_ARRAY_CTOR, &args![base + 0x44]);
    e.set(this, NavMeshInfo::unknown_8, 0);
    e.set(this, NavMeshInfo::vtable, 0);
    e.set(this, NavMeshInfo::cell_id, 0);
    e.set(this, NavMeshInfo::world_space, 0);
    e.set(this, NavMeshInfo::cell_key, 0xdead_dead);
    for i in 0..3 {
        let word = e.global::<u32>(ZERO_POINT + 4 * i);
        e.mem.set_u32(base + 0x10 + 4 * i, word);
    }
    e.mem.set_u32(base + 0x58, 0);
    e.set(this, NavMeshInfo::navmesh, 0);
    e.mem.set_u32(base + 0x20, 0.0f32.to_bits());
    this
}

// Typed from 00690830
/// The info's world space (`thiscall(info)`), else the world space of its cell's form (`004839c0`).
pub fn info_world_space(e: &mut Engine, this: Ptr<NavMeshInfo>) -> u32 {
    let w = e.get(this, NavMeshInfo::world_space);
    if w != 0 {
        return w;
    }
    let cell = e.get(this, NavMeshInfo::cell_id);
    e.call(CELL_WORLD_SPACE, &args![cell]).u32()
}

// Typed from 00690800
/// `NavMeshInfo::GetParentWorldSpace` (`thiscall(info)`): [`info_world_space`] cast to a world space
/// (`00ec43fb`).
pub fn parent_world_space(e: &mut Engine, this: Ptr<NavMeshInfo>) -> u32 {
    let w = typed_call!(FAMILY, 0x0069_0830, info_world_space(e, this));
    e.call(DYNAMIC_CAST, &args![w, 0u32, CAST_FROM, CAST_TO, 0u32])
        .u32()
}

// Typed from 0069dfb0
/// Whether the info's navmesh is loaded (`thiscall(info)`).
pub fn is_loaded(e: &mut Engine, this: Ptr<NavMeshInfo>) -> bool {
    e.get(this, NavMeshInfo::navmesh) != 0
}

// Typed from 006a1b60
/// The info's navmesh (`thiscall(info)`).
pub fn info_mesh(e: &mut Engine, this: Ptr<NavMeshInfo>) -> u32 {
    e.get(this, NavMeshInfo::navmesh)
}

// Typed from 00693d70
/// `Pathing::FindReferenceByFormId` (`thiscall(pathing, id)`): the reference the map at +0x1c holds
/// for the id (`00853130`), or null.
pub fn reference_by_id(e: &mut Engine, this: Ptr, id: u32) -> u32 {
    e.with_stack(4, |e, found| {
        if e.call(MAP_LOOKUP, &args![this.byte_add(0x1c), id, found])
            .u8()
            != 0
        {
            e.mem.u32(found.addr())
        } else {
            0
        }
    })
}

// Typed from 006b77e0
/// `NavMeshInfoMap::FindNavMeshInfoForCell` (`thiscall(map, cell)`): null for no cell; an interior's
/// through `006b78b0`; an exterior's by its world space and the key of its grid position.
pub fn info_for_cell(e: &mut Engine, this: Ptr, cell: Ptr) -> u32 {
    if cell.is_null() {
        return 0;
    }
    if e.call(IS_INTERIOR, &args![cell]).u8() != 0 {
        return e.call(INTERIOR_INFO, &args![this, cell]).u32();
    }
    let y = e.call(CELL_Y, &args![cell]).u32();
    let x = e.call(CELL_X, &args![cell]).u32();
    let key = e.call(CELL_KEY, &args![x, y]).u32();
    let world = typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_ddd0,
        crate::cell_refs::cell_members::world_space(e, cell.addr())
    );
    typed_call!(
        FAMILY,
        0x006b_7850,
        info_in_world(e, this, Ptr::new(world), key)
    )
}

// Typed from 006b7850
/// The navmesh info of a world space's cell (`thiscall(map, world, key)`): the world's map by its form
/// id (`00853130` on the map at +0x2c), then the info by the key's hash (`00464f30`); null when either
/// is missing.
pub fn info_in_world(e: &mut Engine, this: Ptr, world: Ptr, key: u32) -> u32 {
    e.with_stack(8, |e, locals| {
        let (map_slot, info_slot) = (locals, locals.byte_add(4));
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, world));
        if e.call(MAP_LOOKUP, &args![this.byte_add(0x2c), id, map_slot])
            .u8()
            == 0
        {
            return 0;
        }
        let hashed = e.call(KEY_HASH, &args![key]).u32();
        let map = e.mem.u32(map_slot.addr());
        if e.call(MAP_LOOKUP, &args![map, hashed, info_slot]).u8() == 0 {
            return 0;
        }
        e.mem.u32(info_slot.addr())
    })
}

// Typed from 006d6f40
/// `Pathing::GetPotentialNavMeshInfoForLocation` (`cdecl(cell)`): [`info_for_cell`] on the pathing
/// singleton's info map (`0045af00`).
pub fn potential_info(e: &mut Engine, cell: u32) -> u32 {
    let pathing = e.global::<u32>(PATHING);
    let map = e.call(PATHING_INFO_MAP, &args![pathing]).u32();
    typed_call!(
        FAMILY,
        0x006b_77e0,
        info_for_cell(e, Ptr::new(map), Ptr::new(cell))
    )
}

// Typed from 006d6f60
/// `Pathing::GetPotentialNavMeshInfoForLocation` (`cdecl(world, key)`): [`info_in_world`] on the
/// pathing singleton's info map.
pub fn potential_info_in_world(e: &mut Engine, world: u32, key: u32) -> u32 {
    let pathing = e.global::<u32>(PATHING);
    let map = e.call(PATHING_INFO_MAP, &args![pathing]).u32();
    typed_call!(
        FAMILY,
        0x006b_7850,
        info_in_world(e, Ptr::new(map), Ptr::new(world), key)
    )
}

/// Forward deletion through the secondary base at offset 0x1c.
// Typed from 00692940
pub fn delete_from_secondary_base(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let mesh = this.addr().wrapping_sub(0x1c);
    e.call(0x0068_ed30, &args![mesh, flags]).ptr()
}

// ---------------------------------------------------------------------------
// Batch 27a: the mesh's constructor and destructor, its parent space and check, the matching
// edge record, the grid cell lookups, the cover list, the static avoid nodes and the two map
// instances.
// ---------------------------------------------------------------------------

/// `NavMesh` vtable, `TESChildCell` vtable and `NiRefObject` vtable (`0106a0b4`, `0106a0a8`,
/// `0106a09c`), stored by the constructor and the destructor.
const NAV_MESH_VTABLE: u32 = 0x0106_a0b4;
const CHILD_CELL_VTABLE: u32 = 0x0106_a0a8;
const REF_OBJECT_VTABLE: u32 = 0x0106_a09c;
/// Offsets of the `TESChildCell` and `NiRefObject` bases inside a `NavMesh`, and of its POV map.
const CHILD_CELL_BASE: u32 = 0x18;
const REF_OBJECT_BASE: u32 = 0x1c;
const POV_MAP_OFFSET: u32 = 0x88;
/// Size of a `NavMesh`, for the allocator's free call, and its `TESForm::cFormType`.
const NAV_MESH_SIZE: u32 = 0x108;
const NAV_MESH_FORM_TYPE: u32 = 0x43;
/// Bucket count of the triangle-to-obstacle map and the POV map.
const MAP_BUCKETS: u32 = 0x25;
/// The two map instances' vtables (`0106aba4`, `0106abc4`).
const OBSTACLE_MAP_VTABLE: u32 = 0x0106_aba4;
const POV_MAP_VTABLE: u32 = 0x0106_abc4;
/// `NavMeshInfo` fields these functions read: `uiFlags` (+0x08, bit 0x10) and `pNavMesh` (+0x54).
const INFO_FLAGS: u32 = 0x08;
const INFO_NAV_MESH: u32 = 0x54;
/// Flag bit set on the triangle of a static avoid node.
const TRIANGLE_FLAG_HAS_AVOID_NODE: u32 = 0x8000_0000;
/// `TESObjectCELL` virtual slot 0x90: `GetFormDetailedString(BSString*)`.
const GET_FORM_DETAILED_STRING_SLOT: u32 = 0x90;
/// Values the mesh check reads from the exe's data: the largest vertex coordinate magnitude
/// (a `double`, `0106ab98`), the `double` 0.0 the triangle normal's z is compared with
/// (`01012060`), the `double` 4096.0 (a cell's width, `01017a10`) and the `TES` instance
/// (`011dea10`).
const MAX_COORDINATE: u32 = 0x0106_ab98;
const ZERO: u32 = 0x0101_2060;
const CELL_WIDTH: u32 = 0x0101_7a10;
const TES_INSTANCE: u32 = 0x011d_ea10;

/// Callees outside the family.
const TES_FORM_CONSTRUCTOR: u32 = 0x0048_3370;
const TES_FORM_DESTRUCTOR: u32 = 0x0048_3630;
const CHILD_CELL_CONSTRUCTOR: u32 = 0x0053_3240;
const REF_OBJECT_CONSTRUCTOR: u32 = 0x0049_68b0;
const REF_OBJECT_DESTRUCTOR: u32 = 0x0049_6910;
const SET_FORM_TYPE: u32 = 0x004f_15a0;
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const ARRAY_CONSTRUCTOR_VERTICES: u32 = 0x0069_1a60;
const ARRAY_CONSTRUCTOR_TRIANGLES: u32 = 0x0069_1b10;
const ARRAY_CONSTRUCTOR_EXTRA_INFO: u32 = 0x0069_1bc0;
const ARRAY_CONSTRUCTOR_DOOR_PORTALS: u32 = 0x0069_1d40;
const ARRAY_CONSTRUCTOR_CLOSED_DOORS: u32 = 0x0069_1d90;
const OBSTACLES_CONSTRUCTOR: u32 = 0x0069_1f60;
const AVOID_NODES_CONSTRUCTOR: u32 = 0x0069_1fb0;
const ARRAY_CLEAR: u32 = 0x0084_54f0;
const OBSTACLES_CLEAR: u32 = 0x006c_6200;
const ARRAY_DESTRUCTOR_VERTICES: u32 = 0x0069_1a90;
const ARRAY_DESTRUCTOR_TRIANGLES: u32 = 0x0069_1b40;
const ARRAY_DESTRUCTOR_EXTRA_INFO: u32 = 0x0069_1bf0;
const ARRAY_DESTRUCTOR_DOOR_PORTALS: u32 = 0x0069_1d70;
const ARRAY_DESTRUCTOR_CLOSED_DOORS: u32 = 0x0069_1dc0;
const MAP_DESTRUCTOR: u32 = 0x0069_1ea0;
const OBSTACLES_DESTRUCTOR: u32 = 0x0069_1f90;
const AVOID_NODES_DESTRUCTOR: u32 = 0x0069_1fe0;
const INFO_SET_NAV_MESH: u32 = 0x005a_8040;
const GET_PARENT_CELL: u32 = 0x0059_bb30;
const CELL_IS_INTERIOR: u32 = 0x0042_5fd0;
const CELL_GET_X: u32 = 0x0054_4c30;
const CELL_GET_Y: u32 = 0x0054_4c60;
const WORLD_SPACE_GET_CELL: u32 = 0x0058_75a0;
const CELL_GET_NAV_MESHES: u32 = 0x0070_ec90;
const NAV_MESH_ARRAY_SIZE: u32 = 0x0062_0b80;
const NAV_MESH_ARRAY_GET: u32 = 0x0046_4f60;
const POINTER_DEREFERENCE: u32 = 0x0045_8b50;
const NEIGHBOUR_CHECK: u32 = 0x005d_4a40;
const POINTER_CONSTRUCT: u32 = 0x0042_fb00;
const POINTER_DESTRUCT: u32 = 0x0042_fa40;
const STRING_CONSTRUCT: u32 = 0x0040_37b0;
const STRING_DESTRUCT: u32 = 0x0040_37d0;
const DEBUG_PRINT: u32 = 0x005b_5e40;
const FINITE: u32 = 0x00ec_7595;
const FLOAT_TO_INT: u32 = 0x00ec_62c0;
const CLAMP_INT: u32 = 0x0064_7ba0;
const UNSIGNED_MAX: u32 = 0x0040_3940;
const UNSIGNED_MIN: u32 = 0x0042_f5a0;
const FLIP_TRIANGLE: u32 = 0x0069_5660;
const DOOR_PORTAL_ELEMENT: u32 = 0x0084_4160;
const GRID_CELL_CONTAINS: u32 = 0x0069_da10;
const ARRAY_PUSH_WORD: u32 = 0x007c_b2e0;
const AVOID_NODE_ADD: u32 = 0x0069_2000;
const ARRAY_IS_EMPTY: u32 = 0x0076_b610;
const U16_ELEMENT: u32 = 0x005e_eda0;
const PORTAL_HOLDER_860: u32 = 0x0069_0860;
const GET_NAV_MESH_INFO_MAP: u32 = 0x0045_af00;
const DELETE_NAV_MESH_INFO: u32 = 0x006b_6a00;
const MAP_BASE_CONSTRUCTOR: u32 = 0x0069_18c0;
const POV_MAP_BASE_CONSTRUCTOR: u32 = 0x0069_1de0;
const OBSTACLE_MAP_DESTRUCTOR_BODY: u32 = 0x0069_19a0;
/// Format strings of the problems `check_mesh` reports, in the order it checks them.
const FORMAT_BAD_X: u32 = 0x0106_ab40;
const FORMAT_BAD_Y: u32 = 0x0106_aae8;
const FORMAT_BAD_Z: u32 = 0x0106_aa90;
const FORMAT_MANY_TRIANGLES: u32 = 0x0106_aa28;
const FORMAT_BAD_TRIANGLE_INDEX: u32 = 0x0106_a9c0;
const FORMAT_DOWNFACING: u32 = 0x0106_a960;
const FORMAT_BAD_EXTRA_INFO_INDEX: u32 = 0x0106_a8f0;
const FORMAT_BAD_PORTAL_TRIANGLE: u32 = 0x0106_a860;
const FORMAT_PORTAL_OTHER_WORLD_SPACE: u32 = 0x0106_a7d8;
const FORMAT_DEGENERATE_01: u32 = 0x0106_a770;
const FORMAT_DEGENERATE_02: u32 = 0x0106_a708;
const FORMAT_DEGENERATE_12: u32 = 0x0106_a6a0;
const FORMAT_SAME_NEIGHBOUR_01: u32 = 0x0106_a640;
const FORMAT_SAME_NEIGHBOUR_02: u32 = 0x0106_a5e0;
const FORMAT_SAME_NEIGHBOUR_12: u32 = 0x0106_a580;
const FORMAT_OPPOSITE_NORMALS: u32 = 0x0106_a520;
const FORMAT_PORTAL_WITHOUT_MATCH: u32 = 0x0106_a480;
const FORMAT_MISSING_LINK: u32 = 0x0106_a418;
const FORMAT_MISSING_PORTAL: u32 = 0x0106_a3b0;
const FORMAT_LINK_NOT_RETURNED: u32 = 0x0106_a330;
const FORMAT_VERTICES_MISMATCH: u32 = 0x0106_a2c8;
const FORMAT_COVER_MISSING_TRIANGLE: u32 = 0x0106_a260;
const FORMAT_COVER_WITHOUT_COVER: u32 = 0x0106_a1f0;

/// `BSSimpleArray` size getter (`iSize`, +8).
#[inline(always)]
fn array_size(e: &mut Engine, array: Ptr<SimpleArray>) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array))
}

// Typed from 0068eb80
/// `NavMesh::NavMesh` (Xbox PDB): constructs the form and its two bases, stores the three
/// vtables, constructs every array and map member, sets the form type to `0x43`, clears the
/// parent cell and info pointers, and allocates the triangle-to-obstacle map (16 bytes, 0x25
/// buckets; null when the allocation fails). Returns `this`.
pub fn mesh_new(e: &mut Engine, this: Ptr<NavMesh>) -> Ptr<NavMesh> {
    e.call(TES_FORM_CONSTRUCTOR, &args![this]);
    e.call(
        CHILD_CELL_CONSTRUCTOR,
        &args![this.byte_add(CHILD_CELL_BASE)],
    );
    e.call(
        REF_OBJECT_CONSTRUCTOR,
        &args![this.byte_add(REF_OBJECT_BASE)],
    );
    e.mem.set_u32(this.addr(), NAV_MESH_VTABLE);
    e.mem
        .set_u32(this.addr() + CHILD_CELL_BASE, CHILD_CELL_VTABLE);
    e.mem
        .set_u32(this.addr() + REF_OBJECT_BASE, REF_OBJECT_VTABLE);
    e.call(
        ARRAY_CONSTRUCTOR_VERTICES,
        &args![this.at(NavMesh::vertices)],
    );
    e.call(
        ARRAY_CONSTRUCTOR_TRIANGLES,
        &args![this.at(NavMesh::triangles)],
    );
    e.call(
        ARRAY_CONSTRUCTOR_EXTRA_INFO,
        &args![this.at(NavMesh::edge_infos)],
    );
    e.call(
        ARRAY_CONSTRUCTOR_DOOR_PORTALS,
        &args![this.at(NavMesh::door_portals)],
    );
    e.call(
        ARRAY_CONSTRUCTOR_CLOSED_DOORS,
        &args![this.at(NavMesh::closed_doors)],
    );
    typed_call!(
        FAMILY,
        0x0069_17d0,
        super::search::index_array_new(e, this.at(NavMesh::cover))
    );
    typed_call!(
        FAMILY,
        0x0069_1720,
        pov_map_new(e, this.byte_add(POV_MAP_OFFSET).cast(), MAP_BUCKETS)
    );
    typed_call!(
        FAMILY,
        0x0069_17d0,
        super::search::index_array_new(e, this.at(NavMesh::closest_povs))
    );
    typed_call!(
        FAMILY,
        0x0069_d280,
        super::element_array::grid_new(e, this.at(NavMesh::grid))
    );
    e.call(OBSTACLES_CONSTRUCTOR, &args![this.at(NavMesh::obstacles)]);
    typed_call!(
        FAMILY,
        0x0069_17d0,
        super::search::index_array_new(e, this.at(NavMesh::obstacle_povs))
    );
    e.call(
        AVOID_NODES_CONSTRUCTOR,
        &args![this.at(NavMesh::avoid_nodes)],
    );
    e.call(SET_FORM_TYPE, &args![this, NAV_MESH_FORM_TYPE]);
    e.set(this, NavMesh::water, 0);
    e.set(this, NavMesh::info, 0);
    let block = e.call(OPERATOR_NEW, &args![0x10u32]).ptr::<()>();
    let map = if block.is_null() {
        0u32
    } else {
        typed_call!(
            FAMILY,
            0x0069_16f0,
            obstacle_map_new(e, block.cast(), MAP_BUCKETS)
        )
        .addr()
    };
    e.set(this, NavMesh::obstacle_map, map);
    this
}

// Typed from 0068ed30
/// The `NavMesh` scalar deleting destructor: runs the destructor body (`0068ed70`), then frees
/// the 0x108-byte object when bit 0 of `flags` is set. Returns `this`.
pub fn mesh_delete(e: &mut Engine, this: Ptr<NavMesh>, flags: u32) -> Ptr<NavMesh> {
    typed_call!(FAMILY, 0x0068_ed70, mesh_destroy(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), NAV_MESH_SIZE)
        );
    }
    this
}

// Typed from 0068ed70
/// The `NavMesh` destructor body: restores the three vtables, empties the vertex, triangle,
/// extra-info, door-portal and cover arrays and the grid, detaches itself from its
/// `NavMeshInfo` (`pNavMesh` = null), deletes the triangle-to-obstacle map through its virtual
/// destructor, then destroys the members in reverse order and finally the `NiRefObject` base
/// and the form.
pub fn mesh_destroy(e: &mut Engine, this: Ptr<NavMesh>) {
    e.mem.set_u32(this.addr(), NAV_MESH_VTABLE);
    e.mem
        .set_u32(this.addr() + CHILD_CELL_BASE, CHILD_CELL_VTABLE);
    e.mem
        .set_u32(this.addr() + REF_OBJECT_BASE, REF_OBJECT_VTABLE);
    for array in [
        this.at(NavMesh::vertices),
        this.at(NavMesh::triangles),
        this.at(NavMesh::edge_infos),
        this.at(NavMesh::door_portals),
        this.at(NavMesh::cover),
    ] {
        e.call(ARRAY_CLEAR, &args![array, 1u32]);
    }
    typed_call!(
        FAMILY,
        0x0069_d2d0,
        super::element_array::grid_reset(e, this.at(NavMesh::grid))
    );
    let info = e.get(this, NavMesh::info);
    if info != 0 {
        e.call(INFO_SET_NAV_MESH, &args![info, 0u32]);
    }
    let map = e.get(this, NavMesh::obstacle_map);
    if map != 0 {
        // Scalar deleting destructor (slot 0) of the map, with delete.
        e.vcall(map, 0, &args![1u32]);
    }
    e.call(
        AVOID_NODES_DESTRUCTOR,
        &args![this.at(NavMesh::avoid_nodes)],
    );
    typed_call!(
        FAMILY,
        0x0069_1800,
        super::search::index_array_drop(e, this.at(NavMesh::obstacle_povs))
    );
    e.call(OBSTACLES_DESTRUCTOR, &args![this.at(NavMesh::obstacles)]);
    typed_call!(
        FAMILY,
        0x0069_1800,
        super::search::index_array_drop(e, this.at(NavMesh::closest_povs))
    );
    e.call(MAP_DESTRUCTOR, &args![this.byte_add(POV_MAP_OFFSET)]);
    typed_call!(
        FAMILY,
        0x0069_1800,
        super::search::index_array_drop(e, this.at(NavMesh::cover))
    );
    e.call(
        ARRAY_DESTRUCTOR_CLOSED_DOORS,
        &args![this.at(NavMesh::closed_doors)],
    );
    e.call(
        ARRAY_DESTRUCTOR_DOOR_PORTALS,
        &args![this.at(NavMesh::door_portals)],
    );
    e.call(
        ARRAY_DESTRUCTOR_EXTRA_INFO,
        &args![this.at(NavMesh::edge_infos)],
    );
    e.call(
        ARRAY_DESTRUCTOR_TRIANGLES,
        &args![this.at(NavMesh::triangles)],
    );
    e.call(
        ARRAY_DESTRUCTOR_VERTICES,
        &args![this.at(NavMesh::vertices)],
    );
    e.call(
        REF_OBJECT_DESTRUCTOR,
        &args![this.byte_add(REF_OBJECT_BASE)],
    );
    e.call(TES_FORM_DESTRUCTOR, &args![this]);
}

// Typed from 0068ef70
/// `NavMesh::GetParentSpace` (Xbox PDB): the worldspace of the parent cell (`+0x24`) if it has
/// one, else the parent cell itself; null without a parent cell.
pub fn parent_space(e: &mut Engine, this: Ptr<NavMesh>) -> Ptr {
    let cell = e.get(this, NavMesh::water);
    if cell == 0 {
        return Ptr::NULL;
    }
    let world_space = typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_ddd0,
        crate::cell_refs::cell_members::world_space(e, cell)
    );
    if world_space != 0 {
        Ptr::new(typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_ddd0,
            crate::cell_refs::cell_members::world_space(e, cell)
        ))
    } else {
        Ptr::new(cell)
    }
}

// Typed from 0068f160
/// Stores the addresses of the three vertices of triangle `triangle` at `first`, `second` and
/// `third`.
pub fn triangle_vertex_points(
    e: &mut Engine,
    this: Ptr<NavMesh>,
    index: u16,
    first: Ptr,
    second: Ptr,
    third: Ptr,
) {
    let tri = typed_call!(FAMILY, 0x0055_82f0, triangle(e, this, index));
    for (corner, out) in [(0u32, first), (1, second), (2, third)] {
        let index = typed_call!(FAMILY, 0x0055_82d0, vertex(e, tri, corner));
        let point = typed_call!(FAMILY, 0x0068_f0a0, vertex_point(e, this, index));
        e.mem.set_u32(out.addr(), point.addr());
    }
}

// Typed from 0068f2e0
/// `NavMeshInfo` method: stores the info's navmesh pointer (`pNavMesh`, +0x54) at `result`, or
/// null when the info is flagged (`0068f320`); returns whether the stored pointer is non-null.
pub fn info_to_mesh(e: &mut Engine, this: Ptr, result: Ptr) -> bool {
    if e.call(IS_FORMLESS, &args![this]).bool() {
        e.mem.set_u32(result.addr(), 0);
        false
    } else {
        let mesh = e.mem.u32(this.addr() + INFO_NAV_MESH);
        e.mem.set_u32(result.addr(), mesh);
        mesh != 0
    }
}

// Typed from 0068f320
/// `NavMeshInfo` method: whether bit 0x10 of `uiFlags` (+0x08) is set.
pub fn info_formless(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr() + INFO_FLAGS) & 0x10 != 0
}

// Typed from 0068f340
/// `NavMesh::GetMatchingEdge` (Xbox PDB): finds the edge on the other side of the edge named by
/// `edge_ref` (triangle index `u16` at +4, edge number at +8), and stores the other mesh's
/// `NavMeshInfo` at `result + 0`, the other triangle at `result + 4` (`u16`) and the other edge
/// at `result + 8`. Returns whether a match exists.
pub fn matching_edge_ref(e: &mut Engine, this: Ptr<NavMesh>, edge_ref: Ptr, result: Ptr) -> bool {
    e.with_stack(12, |e, locals| {
        // The matched mesh (+0), the matched triangle (+4), the matched edge (+8, starts at -1).
        e.mem.set_u32(locals.addr() + 8, 0xffff_ffff);
        let triangle = e.mem.u16(edge_ref.addr() + 4);
        let edge = e.mem.i32(edge_ref.addr() + 8);
        let found = typed_call!(
            FAMILY,
            0x0068_f460,
            matching_edge(
                e,
                this,
                triangle,
                edge,
                locals,
                locals.byte_add(4),
                locals.byte_add(8)
            )
        );
        if found {
            let mesh = e.mem.u32(locals.addr());
            let info = typed_call!(FAMILY, 0x0068_efb0, info(e, Ptr::<NavMesh>::new(mesh)));
            e.mem.set_u32(result.addr(), info);
            let other_triangle = e.mem.u16(locals.addr() + 4);
            e.mem.set_u16(result.addr() + 4, other_triangle);
            let other_edge = e.mem.u32(locals.addr() + 8);
            e.mem.set_u32(result.addr() + 8, other_edge);
        }
        found
    })
}

// Typed from 0068f6b0
/// `DoorPortals[index]` through the array's element getter (`00844160`); returns its result.
pub fn door_portal(e: &mut Engine, this: Ptr<NavMesh>, index: u16) -> u32 {
    e.call(
        DOOR_PORTAL_ELEMENT,
        &args![this.at(NavMesh::door_portals), index],
    )
    .u32()
}

/// One report of [`check_mesh`]: the format, then the navmesh's form id, the cell text's
/// characters and the numbers `extra`, to the debug print.
fn report(e: &mut Engine, this: Ptr<NavMesh>, text: Ptr, format: u32, extra: &[u32]) {
    let characters = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text));
    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    let mut words = vec![format, form_id, characters];
    words.extend_from_slice(extra);
    e.call(DEBUG_PRINT, &words);
}

/// Whether one coordinate (`offset` 0, 4 or 8) of vertex `index` is finite and not larger than
/// the limit in magnitude.
fn vertex_coordinate_ok(
    e: &mut Engine,
    vertices: Ptr<SimpleArray>,
    index: u32,
    offset: u32,
) -> bool {
    let vertex = typed_call!(FAMILY, 0x006a_1440, entry_12(e, vertices, index));
    let value = e.mem.f32(vertex + offset);
    if e.call(FINITE, &args![value as f64]).i32() == 0 {
        return false;
    }
    let vertex = typed_call!(FAMILY, 0x006a_1440, entry_12(e, vertices, index));
    let value = e.mem.f32(vertex + offset);
    let magnitude = e.call(0x0040_8840, &args![value]).f64();
    let limit: f64 = e.global(MAX_COORDINATE);
    !matches!(
        magnitude.partial_cmp(&limit),
        Some(std::cmp::Ordering::Greater)
    )
}

// Typed from 0068f6d0
/// `NavMesh::CheckNavMesh` (Xbox PDB): validates the mesh, repairs what it can and reports each
/// problem through the debug print (format, form id, cell text, numbers). Checks, in order:
/// vertex coordinates (finite, below 1e14; stops at the first bad one), a large triangle count
/// (2000 or more), triangle neighbour indexes (bad ones are cleared), downfacing triangles
/// (flipped), extra-info indexes and portals (bad ones are deleted; a portal must reach a
/// triangle that exists and a mesh in the same worldspace), degenerate triangles, two edges
/// pointing to the same neighbour, opposite normals and missing portal data between
/// neighbouring triangles, links the neighbour does not return and shared vertices that do not
/// match, and the cover list. It ends with the cross-cell portal check `006908f0` (its result is
/// not used). Returns true if no problem was found. The word argument is not read.
#[allow(clippy::cast_possible_truncation)]
pub fn check_mesh(e: &mut Engine, this: Ptr<NavMesh>, _unused_1: u32) -> bool {
    let mut problems = false;
    let text = Ptr::<()>::new(e.mem.alloc(8));
    e.call(STRING_CONSTRUCT, &args![text]);
    let cell = e.call(GET_PARENT_CELL, &args![this]).u32();
    e.vcall(cell, GET_FORM_DETAILED_STRING_SLOT, &args![text]);

    let vertices = this.at(NavMesh::vertices);
    let triangles = this.at(NavMesh::triangles);

    // Vertex coordinates; the first bad one ends this check.
    let mut index = 0u32;
    'vertices: while index < array_size(e, vertices) {
        for (offset, format) in [(0u32, FORMAT_BAD_X), (4, FORMAT_BAD_Y), (8, FORMAT_BAD_Z)] {
            if !vertex_coordinate_ok(e, vertices, index, offset) {
                report(e, this, text, format, &[]);
                problems = true;
                break 'vertices;
            }
        }
        index += 1;
    }

    if array_size(e, triangles) >= 2000 {
        let count = array_size(e, triangles);
        report(e, this, text, FORMAT_MANY_TRIANGLES, &[count]);
    }

    // Neighbour indexes out of range, and downfacing triangles.
    let mut t = 0u32;
    while t < array_size(e, triangles) {
        let tri = typed_call!(FAMILY, 0x0055_8dd0, triangle_at(e, triangles, t));
        for edge in 0..3i32 {
            if !typed_call!(FAMILY, 0x0068_f1d0, edge_flag(e, tri, edge as u32))
                && typed_call!(FAMILY, 0x0068_f200, has_link(e, tri, edge))
            {
                let neighbour = typed_call!(FAMILY, 0x0068_f2c0, link(e, tri, edge));
                if neighbour as u32 >= array_size(e, triangles) {
                    report(e, this, text, FORMAT_BAD_TRIANGLE_INDEX, &[t, edge as u32]);
                    typed_call!(
                        FAMILY,
                        0x0069_07d0,
                        super::triangle::clear_edge_info_to(e, tri, edge as u32, NO_TRIANGLE)
                    );
                    problems = true;
                }
            }
        }
        e.with_stack(0x10, |e, normal| {
            typed_call!(
                FAMILY,
                0x0069_71e0,
                plane_normal(e, this, normal.cast(), t as u16)
            );
            let z = e.mem.f32(normal.addr() + 8);
            let zero: f64 = e.global(ZERO);
            if matches!(
                (z as f64).partial_cmp(&zero),
                Some(std::cmp::Ordering::Less)
            ) {
                report(e, this, text, FORMAT_DOWNFACING, &[t]);
                e.call(FLIP_TRIANGLE, &args![this, t as u16]);
                problems = true;
            }
        });
        t += 1;
    }

    // Extra edge info: indexes and portals.
    let mut t = 0u32;
    while t < array_size(e, triangles) {
        let tri = typed_call!(FAMILY, 0x0055_82f0, triangle(e, this, t as u16));
        for edge in 0..3i32 {
            if !typed_call!(FAMILY, 0x0068_f1d0, edge_flag(e, tri, edge as u32)) {
                continue;
            }
            let slot = typed_call!(FAMILY, 0x0068_f2c0, link(e, tri, edge));
            let infos = this.at(NavMesh::edge_infos);
            if slot as u32 >= array_size(e, infos) {
                report(
                    e,
                    this,
                    text,
                    FORMAT_BAD_EXTRA_INFO_INDEX,
                    &[t, edge as u32],
                );
                typed_call!(
                    FAMILY,
                    0x0069_0790,
                    super::triangle::clear_edge_info(e, tri, edge as u32)
                );
                problems = true;
                continue;
            }
            let info = Ptr::<EdgeInfo>::new(typed_call!(
                FAMILY,
                0x0068_f230,
                edge_info(e, this, t as u16, edge)
            ));
            if e.get(info, EdgeInfo::info) == 0 {
                let slot = typed_call!(FAMILY, 0x0068_f2c0, link(e, tri, edge));
                typed_call!(
                    FAMILY,
                    0x0069_0e90,
                    super::navmesh_records::delete_extra_edge_info(e, this, slot)
                );
                problems = true;
                continue;
            }
            if e.get(info, EdgeInfo::triangle) == NO_TRIANGLE {
                let slot = typed_call!(FAMILY, 0x0068_f2c0, link(e, tri, edge));
                typed_call!(
                    FAMILY,
                    0x0069_0e90,
                    super::navmesh_records::delete_extra_edge_info(e, this, slot)
                );
                problems = true;
                continue;
            }
            let portal_info = e.get(info, EdgeInfo::info);
            let other_triangle = e.get(info, EdgeInfo::triangle);
            let holder = Ptr::<()>::new(e.mem.alloc(8));
            e.call(POINTER_CONSTRUCT, &args![holder]);
            let mut cleared = false;
            if e.call(PORTAL_HOLDER_860, &args![portal_info, holder])
                .bool()
            {
                let other = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                let other_count = typed_call!(
                    FAMILY,
                    0x0055_8200,
                    triangle_count(e, Ptr::<NavMesh>::new(other))
                );
                if other_triangle as u32 >= other_count {
                    let other = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                    let other_id = typed_call!(
                        leaf::FAMILY,
                        0x0084_e3a0,
                        leaf::word_at_c(e, Ptr::<()>::new(other))
                    );
                    report(
                        e,
                        this,
                        text,
                        FORMAT_BAD_PORTAL_TRIANGLE,
                        &[t, edge as u32, other_id, other_triangle as u32],
                    );
                    let slot = typed_call!(FAMILY, 0x0068_f2c0, link(e, tri, edge));
                    typed_call!(
                        FAMILY,
                        0x0069_0e90,
                        super::navmesh_records::delete_extra_edge_info(e, this, slot)
                    );
                    problems = true;
                    cleared = true;
                }
            }
            if !cleared {
                let cell = e.call(GET_PARENT_CELL, &args![this]).u32();
                let own_space = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_ddd0,
                    crate::cell_refs::cell_members::world_space(e, cell)
                );
                let portal_space = typed_call!(
                    FAMILY,
                    0x0069_0800,
                    parent_world_space(e, Ptr::<NavMeshInfo>::new(portal_info))
                );
                if own_space != portal_space {
                    let portal_id =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, portal_info));
                    report(
                        e,
                        this,
                        text,
                        FORMAT_PORTAL_OTHER_WORLD_SPACE,
                        &[t, edge as u32, portal_id],
                    );
                    let slot = typed_call!(FAMILY, 0x0068_f2c0, link(e, tri, edge));
                    typed_call!(
                        FAMILY,
                        0x0069_0e90,
                        super::navmesh_records::delete_extra_edge_info(e, this, slot)
                    );
                    problems = true;
                }
            }
            e.call(POINTER_DESTRUCT, &args![holder]);
            e.mem.free(holder.addr());
        }
        t += 1;
    }

    // Degenerate triangles: two corners share a vertex.
    let mut t = 0u32;
    while t < array_size(e, triangles) {
        let tri = typed_call!(FAMILY, 0x0055_82f0, triangle(e, this, t as u16));
        for (a, b, format) in [
            (0u32, 1, FORMAT_DEGENERATE_01),
            (0, 2, FORMAT_DEGENERATE_02),
            (1, 2, FORMAT_DEGENERATE_12),
        ] {
            if typed_call!(FAMILY, 0x0055_82d0, vertex(e, tri, a))
                == typed_call!(FAMILY, 0x0055_82d0, vertex(e, tri, b))
            {
                let shared = typed_call!(FAMILY, 0x0055_82d0, vertex(e, tri, a));
                report(e, this, text, format, &[t, u32::from(shared)]);
                problems = true;
            }
        }
        t += 1;
    }

    // Two edges leading to the same neighbour.
    let mut t = 0u32;
    while t < array_size(e, triangles) {
        let tri = typed_call!(FAMILY, 0x0055_82f0, triangle(e, this, t as u16));
        for (a, b, format) in [
            (0i32, 1, FORMAT_SAME_NEIGHBOUR_01),
            (0, 2, FORMAT_SAME_NEIGHBOUR_02),
            (1, 2, FORMAT_SAME_NEIGHBOUR_12),
        ] {
            if typed_call!(FAMILY, 0x0068_f2c0, link(e, tri, a))
                == typed_call!(FAMILY, 0x0068_f2c0, link(e, tri, b))
                && typed_call!(FAMILY, 0x0068_f2c0, link(e, tri, a)) != NO_TRIANGLE
                && typed_call!(FAMILY, 0x0068_f1d0, edge_flag(e, tri, a as u32))
                    == typed_call!(FAMILY, 0x0068_f1d0, edge_flag(e, tri, b as u32))
            {
                let shared = typed_call!(FAMILY, 0x0068_f2c0, link(e, tri, a));
                report(e, this, text, format, &[t, u32::from(shared)]);
                problems = true;
            }
        }
        t += 1;
    }

    // Triangles sharing an edge: orientation and portal data.
    let mut t = 0u32;
    while t < array_size(e, triangles) {
        let tri = typed_call!(FAMILY, 0x0055_82f0, triangle(e, this, t as u16));
        for edge in 0..3i32 {
            let next_edge = (edge + 1) % 3;
            let edge_start = typed_call!(FAMILY, 0x0055_82d0, vertex(e, tri, edge as u32));
            let edge_end = typed_call!(FAMILY, 0x0055_82d0, vertex(e, tri, next_edge as u32));
            let mut other = 0u32;
            while other < array_size(e, triangles) {
                if other != t {
                    let other_tri =
                        typed_call!(FAMILY, 0x0055_82f0, triangle(e, this, other as u16));
                    for corner in 0..3i32 {
                        if typed_call!(FAMILY, 0x0055_82d0, vertex(e, other_tri, corner as u32))
                            != edge_end
                        {
                            continue;
                        }
                        let corner_next = (corner + 1) % 3;
                        for probe in 0..3i32 {
                            if probe == corner
                                || typed_call!(
                                    FAMILY,
                                    0x0055_82d0,
                                    vertex(e, other_tri, probe as u32)
                                ) != edge_start
                            {
                                continue;
                            }
                            if probe != corner_next {
                                report(e, this, text, FORMAT_OPPOSITE_NORMALS, &[t, other]);
                                problems = true;
                            }
                            if !typed_call!(FAMILY, 0x0068_f1d0, edge_flag(e, tri, edge as u32)) {
                                if typed_call!(FAMILY, 0x0068_f2c0, link(e, tri, edge))
                                    != NO_TRIANGLE
                                {
                                    if typed_call!(
                                        FAMILY,
                                        0x0068_f1d0,
                                        edge_flag(e, other_tri, corner as u32)
                                    ) {
                                        report(
                                            e,
                                            this,
                                            text,
                                            FORMAT_PORTAL_WITHOUT_MATCH,
                                            &[t, edge as u32, other, other, corner as u32],
                                        );
                                        problems = true;
                                    }
                                    if typed_call!(FAMILY, 0x0068_f2c0, link(e, tri, edge)) as u32
                                        != other
                                    {
                                        report(
                                            e,
                                            this,
                                            text,
                                            FORMAT_MISSING_LINK,
                                            &[t, edge as u32, other],
                                        );
                                        problems = true;
                                    }
                                    if typed_call!(FAMILY, 0x0068_f2c0, link(e, other_tri, corner))
                                        as u32
                                        != t
                                    {
                                        report(
                                            e,
                                            this,
                                            text,
                                            FORMAT_MISSING_LINK,
                                            &[other, corner as u32, t],
                                        );
                                        problems = true;
                                    }
                                }
                            } else if !typed_call!(
                                FAMILY,
                                0x0068_f1d0,
                                edge_flag(e, other_tri, corner as u32)
                            ) {
                                report(
                                    e,
                                    this,
                                    text,
                                    FORMAT_MISSING_PORTAL,
                                    &[other, corner as u32],
                                );
                                problems = true;
                            }
                        }
                    }
                }
                other += 1;
            }
        }
        t += 1;
    }

    // Every link must be returned by the neighbour, with matching vertices.
    let mut t = 0u32;
    while t < array_size(e, triangles) {
        let tri = typed_call!(FAMILY, 0x0055_82f0, triangle(e, this, t as u16));
        for edge in 0..3i32 {
            if typed_call!(FAMILY, 0x0068_f1d0, edge_flag(e, tri, edge as u32))
                || typed_call!(FAMILY, 0x0068_f2c0, link(e, tri, edge)) == NO_TRIANGLE
            {
                continue;
            }
            let neighbour = typed_call!(FAMILY, 0x0068_f2c0, link(e, tri, edge));
            let neighbour_tri = typed_call!(FAMILY, 0x0055_82f0, triangle(e, this, neighbour));
            let mut found = false;
            let mut back = 0i32;
            while back < 3 {
                if !typed_call!(
                    FAMILY,
                    0x0068_f1d0,
                    edge_flag(e, neighbour_tri, back as u32)
                ) && typed_call!(FAMILY, 0x0068_f2c0, link(e, neighbour_tri, back))
                    != NO_TRIANGLE
                    && typed_call!(FAMILY, 0x0068_f2c0, link(e, neighbour_tri, back)) as u32 == t
                {
                    found = true;
                    break;
                }
                back += 1;
            }
            if !found {
                let first = typed_call!(FAMILY, 0x0068_f2c0, link(e, tri, edge));
                let second = typed_call!(FAMILY, 0x0068_f2c0, link(e, tri, edge));
                report(
                    e,
                    this,
                    text,
                    FORMAT_LINK_NOT_RETURNED,
                    &[t, u32::from(second), u32::from(first)],
                );
                problems = true;
            }
            if back < 3 {
                let next_edge = (edge + 1) % 3;
                let back_next = (back + 1) % 3;
                let matching = typed_call!(FAMILY, 0x0055_82d0, vertex(e, tri, edge as u32))
                    == typed_call!(
                        FAMILY,
                        0x0055_82d0,
                        vertex(e, neighbour_tri, back_next as u32)
                    )
                    && typed_call!(FAMILY, 0x0055_82d0, vertex(e, tri, next_edge as u32))
                        == typed_call!(FAMILY, 0x0055_82d0, vertex(e, neighbour_tri, back as u32));
                if !matching {
                    let linked = typed_call!(FAMILY, 0x0068_f2c0, link(e, tri, edge));
                    report(
                        e,
                        this,
                        text,
                        FORMAT_VERTICES_MISMATCH,
                        &[t, u32::from(linked)],
                    );
                    problems = true;
                }
            }
        }
        t += 1;
    }

    // The cover list names existing triangles that have cover.
    let cover = this.at(NavMesh::cover);
    let mut cover_index = 0u32;
    while cover_index < array_size(e, cover) {
        let slot = e.call(U16_ELEMENT, &args![cover, cover_index]).u32();
        let cover_triangle = e.mem.u16(slot);
        let tri = typed_call!(FAMILY, 0x0055_82f0, triangle(e, this, cover_triangle));
        if tri.is_null() {
            report(
                e,
                this,
                text,
                FORMAT_COVER_MISSING_TRIANGLE,
                &[cover_index, u32::from(cover_triangle)],
            );
            problems = true;
        } else if !typed_call!(
            FAMILY,
            0x0069_0770,
            super::triangle::has_cover_flags(e, tri)
        ) {
            report(
                e,
                this,
                text,
                FORMAT_COVER_WITHOUT_COVER,
                &[cover_index, u32::from(cover_triangle)],
            );
            problems = true;
        }
        cover_index += 1;
    }

    typed_call!(FAMILY, 0x0069_08f0, check_neighbour_cells(e, this));
    let ok = !problems;
    e.call(STRING_DESTRUCT, &args![text]);
    e.mem.free(text.addr());
    ok
}

// Typed from 006908f0
/// Checks the mesh against the four neighbouring exterior cells: for every navmesh the cell to
/// the west, east, south and north holds, asks `005d4a40` (a debug stub that always accepts)
/// with the mesh, the neighbour, a direction flag (1 for west/east, 0 for south/north) and the
/// border coordinate (the west or south border as a float, the east or north border 4096
/// further); false if the check rejects any. Interior cells always pass. Cells without a
/// navmesh array are skipped.
pub fn check_neighbour_cells(e: &mut Engine, this: Ptr<NavMesh>) -> bool {
    let cell = e.call(GET_PARENT_CELL, &args![this]).u32();
    if e.call(CELL_IS_INTERIOR, &args![cell]).bool() {
        return true;
    }
    let mut ok = true;
    let cell = e.call(GET_PARENT_CELL, &args![this]).u32();
    let x = e.call(CELL_GET_X, &args![cell]).i32();
    let cell = e.call(GET_PARENT_CELL, &args![this]).u32();
    let y = e.call(CELL_GET_Y, &args![cell]).i32();
    let cell_width: f64 = e.global(CELL_WIDTH);

    // (x offset, y offset, direction flag, far border).
    let neighbours: [(i32, i32, u32, bool); 4] = [
        (-1, 0, 1, false),
        (1, 0, 1, true),
        (0, -1, 0, false),
        (0, 1, 0, true),
    ];
    for (dx, dy, horizontal, far) in neighbours {
        let origin = if horizontal == 1 { x } else { y };
        #[allow(clippy::cast_possible_truncation)]
        let mut border = (origin << 12) as f32;
        if far {
            border = to_float((origin << 12) as f64 + cell_width);
        }
        let (x_coordinate, y_coordinate) = if horizontal == 1 {
            (border, 0.0f32)
        } else {
            (0.0f32, border)
        };
        let own_cell = e.call(GET_PARENT_CELL, &args![this]).u32();
        let world_space = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_ddd0,
            crate::cell_refs::cell_members::world_space(e, own_cell)
        );
        let neighbour_cell = e
            .call(WORLD_SPACE_GET_CELL, &args![world_space, x + dx, y + dy])
            .u32();
        if neighbour_cell == 0 {
            continue;
        }
        if e.call(CELL_GET_NAV_MESHES, &args![neighbour_cell]).u32() == 0 {
            continue;
        }
        let mut n = 0u32;
        loop {
            let array = e.call(CELL_GET_NAV_MESHES, &args![neighbour_cell]).u32();
            let count = e.call(NAV_MESH_ARRAY_SIZE, &args![array]).u32();
            if n >= count {
                break;
            }
            let array = e.call(CELL_GET_NAV_MESHES, &args![neighbour_cell]).u32();
            let rejected = e.with_stack(8, |e, holder| {
                let held = e.call(NAV_MESH_ARRAY_GET, &args![array, holder, n]).u32();
                let neighbour_mesh = e.call(POINTER_DEREFERENCE, &args![held]).u32();
                let accepted = e
                    .call(
                        NEIGHBOUR_CHECK,
                        &args![this, neighbour_mesh, horizontal, x_coordinate, y_coordinate],
                    )
                    .bool();
                e.call(POINTER_DESTRUCT, &args![held]);
                !accepted
            });
            if rejected {
                ok = false;
            }
            n += 1;
        }
    }
    ok
}

// Typed from 00690d50
/// `NavMesh::ClearNavMesh` (Xbox PDB): empties the vertex, triangle, extra-info, cover,
/// door-portal and obstacle arrays and the grid, and, if the mesh has a `NavMeshInfo`, deletes
/// that info from the `TES` navmesh info map by the mesh's form id. The word argument is not
/// read.
pub fn clear_mesh(e: &mut Engine, this: Ptr<NavMesh>, _unused_1: u32) {
    for array in [
        this.at(NavMesh::vertices),
        this.at(NavMesh::triangles),
        this.at(NavMesh::edge_infos),
    ] {
        e.call(ARRAY_CLEAR, &args![array, 1u32]);
    }
    typed_call!(
        FAMILY,
        0x0069_d2d0,
        super::element_array::grid_reset(e, this.at(NavMesh::grid))
    );
    e.call(ARRAY_CLEAR, &args![this.at(NavMesh::cover), 1u32]);
    e.call(OBSTACLES_CLEAR, &args![this.at(NavMesh::obstacles), 1u32]);
    e.call(ARRAY_CLEAR, &args![this.at(NavMesh::door_portals), 1u32]);
    if e.get(this, NavMesh::info) != 0 {
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
        let tes: u32 = e.global(TES_INSTANCE);
        let map = e.call(GET_NAV_MESH_INFO_MAP, &args![tes]).u32();
        e.call(DELETE_NAV_MESH_INFO, &args![map, form_id]);
    }
}

// Typed from 00691040
/// Unpacks the six bits that the triangle flags hold for edge `edge` (from bit `16 + 6 * edge`
/// upward): the low four bits go to the `u16` at `value`, bit 4 to the byte at `flag_a` and
/// bit 5 to the byte at `flag_b` (both 0 or 1). The shift count wraps at 32 like the
/// processor's.
#[allow(clippy::cast_possible_truncation)]
pub fn unpack_edge_bits(
    e: &mut Engine,
    this: Ptr<NavMeshTriangle>,
    edge: u16,
    value: Ptr,
    flag_a: Ptr,
    flag_b: Ptr,
) {
    let flags = e.get(this, NavMeshTriangle::flags);
    let shift = (edge as u32).wrapping_mul(6).wrapping_add(0x10);
    let bits = flags >> (shift & 31);
    e.mem.set_u16(value.addr(), (bits & 0xf) as u16);
    e.mem.set_u8(flag_a.addr(), (bits & 0x10 != 0) as u8);
    e.mem.set_u8(flag_b.addr(), (bits & 0x20 != 0) as u8);
}

// Typed from 006910a0
/// Rebuilds the cover array: clears it (keeping the buffer), then appends the index of every
/// triangle that does not have flag `0x20` set and for which `00690770` (the cover flags test)
/// holds.
#[allow(clippy::cast_possible_truncation)]
pub fn rebuild_cover(e: &mut Engine, this: Ptr<NavMesh>) {
    e.call(ARRAY_CLEAR, &args![this.at(NavMesh::cover), 0u32]);
    let count = array_size(e, this.at(NavMesh::triangles));
    for index in 0..count {
        let tri = typed_call!(FAMILY, 0x0055_82f0, triangle(e, this, index as u16));
        if e.get(tri, NavMeshTriangle::flags) & 0x20 != 0 {
            continue;
        }
        let tri = typed_call!(FAMILY, 0x0055_82f0, triangle(e, this, index as u16));
        if typed_call!(
            FAMILY,
            0x0069_0770,
            super::triangle::has_cover_flags(e, tri)
        ) {
            e.with_stack(4, |e, slot| {
                e.mem.set_u16(slot.addr(), index as u16);
                typed_call!(
                    FAMILY,
                    0x0069_1820,
                    super::search::push_index(e, this.at(NavMesh::cover), slot)
                );
            });
        }
    }
}

// Typed from 00691160
/// `NavMeshTriangle::NavMeshTriangle`, by its body: sets the three vertex indexes and the three
/// neighbour slots to `0xFFFF` and the flags to 0. Returns `this`.
pub fn triangle_new(e: &mut Engine, this: Ptr<NavMeshTriangle>) -> Ptr<NavMeshTriangle> {
    for slot in 0..6 {
        e.mem.set_u16(this.addr() + 2 * slot, NO_TRIANGLE);
    }
    e.set(this, NavMeshTriangle::flags, 0);
    this
}

// Typed from 006911c0
/// Number of cells of the mesh's search grid: its side length squared (the side is read through
/// `00559450`, the first word of the grid).
pub fn grid_cell_count(e: &mut Engine, this: Ptr<NavMesh>) -> u32 {
    let grid = this.at(NavMesh::grid);
    let rows = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, grid));
    let columns = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, grid));
    columns.wrapping_mul(rows)
}

// Typed from 006911f0
/// Forwards `index` to `00691210` on the mesh's search grid; returns its result, the address of
/// the cell.
pub fn mesh_cell(e: &mut Engine, this: Ptr<NavMesh>, index: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x0069_1210,
        cell_at_index(e, this.at(NavMesh::grid), index)
    )
}

// Typed from 00691210
/// Address of cell `index` (a 16-byte array) of the grid, null when `index` is not below
/// `iGridSize * iGridSize`.
pub fn cell_at_index(e: &mut Engine, this: Ptr<NavMeshGrid>, index: u32) -> Ptr {
    let size = e.get(this, NavMeshGrid::side);
    if index >= size.wrapping_mul(size) {
        return Ptr::NULL;
    }
    let data = e.get(this, NavMeshGrid::cells);
    Ptr::new(index.wrapping_shl(4).wrapping_add(data))
}

// Typed from 00691240
/// Forwards `point` to `00691260` on the mesh's search grid; returns its result, the cell
/// number.
pub fn mesh_cell_number(e: &mut Engine, this: Ptr<NavMesh>, point: Ptr) -> u32 {
    typed_call!(
        FAMILY,
        0x0069_1260,
        grid_cell_number(e, this.at(NavMesh::grid), point)
    )
}

// Typed from 00691260
/// Cell number (`row * iGridSize + column`) of the grid cell holding the point at `point` (two
/// floats are read).
pub fn grid_cell_number(e: &mut Engine, this: Ptr<NavMeshGrid>, point: Ptr) -> u32 {
    let size = e.get(this, NavMeshGrid::side);
    e.with_stack(8, |e, cell| {
        typed_call!(
            FAMILY,
            0x0069_12a0,
            grid_cell_of_point(e, this, point, cell, cell.byte_add(4))
        );
        let row = e.mem.u32(cell.addr());
        let column = e.mem.u32(cell.addr() + 4);
        row.wrapping_mul(size).wrapping_add(column)
    })
}

/// `floor`, truncation and clamping to `0..size - 1` of one grid coordinate (the sequence
/// `006912a0` runs for its row and its column).
fn grid_coordinate(e: &mut Engine, position: f32, size: u32) -> u32 {
    let rounded = f64::from(typed_call!(
        crate::crt::FAMILY,
        0x0040_6ce0,
        crate::crt::game_wrappers::floor_float(e, position)
    ));
    let cell = e.call(FLOAT_TO_INT, &args![rounded]).i32();
    e.with_stack(4, |e, slot| {
        e.mem.set_i32(slot.addr(), cell);
        e.call(CLAMP_INT, &args![slot, 0i32, size.wrapping_sub(1)]);
        e.mem.u32(slot.addr())
    })
}

// Typed from 006912a0
/// Grid cell of the point at `point` (x, y floats): the offset from the grid's minimum corner
/// divided by the section lengths, floored, truncated and clamped to `0..iGridSize - 1`. The
/// row (from y) is stored at `out_row`, the column (from x) at `out_column`.
pub fn grid_cell_of_point(
    e: &mut Engine,
    this: Ptr<NavMeshGrid>,
    point: Ptr,
    out_row: Ptr,
    out_column: Ptr,
) {
    let x = e.mem.f32(point.addr()) as f64;
    let y = e.mem.f32(point.addr() + 4) as f64;
    let min_x = e.get(this, NavMeshGrid::min_x) as f64;
    let min_y = e.get(this, NavMeshGrid::min_y) as f64;
    let offset_x = to_float(x - min_x);
    let offset_y = to_float(y - min_y);
    let column_length = e.get(this, NavMeshGrid::cell_x) as f64;
    let row_length = e.get(this, NavMeshGrid::cell_y) as f64;
    let column_position = to_float(f64::from(offset_x) / column_length);
    let row_position = to_float(f64::from(offset_y) / row_length);
    let size = e.get(this, NavMeshGrid::side);
    let column = grid_coordinate(e, column_position, size);
    e.mem.set_u32(out_column.addr(), column);
    let row = grid_coordinate(e, row_position, size);
    e.mem.set_u32(out_row.addr(), row);
}

// Typed from 00691350
/// Lists the grid cells that triangle `triangle` can touch: clears the word array `out`, finds
/// the smallest and largest row and column of the three vertices (`006912a0`), and for every
/// cell in that rectangle whose list contains the triangle (`006914e0`) appends the cell
/// number. Returns the number of cells found.
pub fn cells_touching_triangle(
    e: &mut Engine,
    this: Ptr<NavMesh>,
    triangle: u16,
    out: Ptr<SimpleArray>,
) -> u32 {
    let tri = typed_call!(
        FAMILY,
        0x0055_8dd0,
        triangle_at(e, this.at(NavMesh::triangles), u32::from(triangle))
    );
    e.call(ARRAY_CLEAR, &args![out, 0u32]);
    let grid = this.at(NavMesh::grid);
    let (mut max_row, mut min_row) = (0u32, u32::MAX);
    let (mut max_column, mut min_column) = (0u32, u32::MAX);
    for corner in 0..3u32 {
        let vertex_index = typed_call!(FAMILY, 0x0055_82d0, vertex(e, tri, corner));
        let vertex = typed_call!(FAMILY, 0x0068_f0a0, vertex_point(e, this, vertex_index));
        let (row, column) = e.with_stack(8, |e, cell| {
            typed_call!(
                FAMILY,
                0x0069_12a0,
                grid_cell_of_point(e, grid, vertex.cast(), cell, cell.byte_add(4))
            );
            (e.mem.u32(cell.addr()), e.mem.u32(cell.addr() + 4))
        });
        max_row = e.call(UNSIGNED_MAX, &args![max_row, row]).u32();
        min_row = e.call(UNSIGNED_MIN, &args![min_row, row]).u32();
        max_column = e.call(UNSIGNED_MAX, &args![max_column, column]).u32();
        min_column = e.call(UNSIGNED_MIN, &args![min_column, column]).u32();
    }
    let mut row = min_row;
    while row < max_row.wrapping_add(1) {
        let mut column = min_column;
        while column < max_column.wrapping_add(1) {
            if typed_call!(
                FAMILY,
                0x0069_14e0,
                cell_contains_triangle(e, grid, triangle, column, row)
            ) {
                let size = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, grid));
                let cell_number = size.wrapping_mul(row).wrapping_add(column);
                e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), cell_number);
                    e.call(ARRAY_PUSH_WORD, &args![out, slot]);
                });
            }
            column = column.wrapping_add(1);
        }
        row = row.wrapping_add(1);
    }
    array_size(e, out)
}

// Typed from 006914e0
/// Whether the list of cell `(column, row)` of the grid (`row * iGridSize + column`) contains
/// triangle `triangle` (`0069da10`).
pub fn cell_contains_triangle(
    e: &mut Engine,
    this: Ptr<NavMeshGrid>,
    triangle: u16,
    column: u32,
    row: u32,
) -> bool {
    let size = e.get(this, NavMeshGrid::side);
    let cell = row.wrapping_mul(size).wrapping_add(column);
    e.call(GRID_CELL_CONTAINS, &args![this, triangle, cell])
        .bool()
}

// Typed from 00691510
/// Adds a static avoid node: builds a `NavMeshStaticAvoidNode` for triangle `triangle` from the
/// point at `point`, `radius` and `cost` (`00691590`), sets flag `0x80000000` on the triangle
/// (`00691570`) and appends the node to the mesh's static avoid nodes (`00692000`); returns
/// what that returns (the new index).
pub fn add_avoid_node(
    e: &mut Engine,
    this: Ptr<NavMesh>,
    point: Ptr,
    triangle: u16,
    radius: f32,
    cost: f32,
) -> u32 {
    e.with_stack(0x28, |e, node| {
        typed_call!(
            FAMILY,
            0x0069_1590,
            avoid_node_new(e, node.cast(), point, triangle, radius, cost)
        );
        let tri = typed_call!(
            FAMILY,
            0x0055_8dd0,
            triangle_at(e, this.at(NavMesh::triangles), u32::from(triangle))
        );
        typed_call!(
            FAMILY,
            0x0069_1570,
            set_triangle_flags(e, tri, TRIANGLE_FLAG_HAS_AVOID_NODE)
        );
        e.call(AVOID_NODE_ADD, &args![this.at(NavMesh::avoid_nodes), node])
            .u32()
    })
}

// Typed from 00691570
/// Sets the bits of `mask` in the triangle's flags.
pub fn set_triangle_flags(e: &mut Engine, this: Ptr<NavMeshTriangle>, mask: u32) {
    let flags = e.get(this, NavMeshTriangle::flags);
    e.set(this, NavMeshTriangle::flags, flags | mask);
}

// Typed from 00691590
/// `NavMeshStaticAvoidNode::NavMeshStaticAvoidNode`, by its body: builds the base (`006915d0`)
/// from `point`, `radius` and `cost` and stores the triangle index. Returns `this`.
pub fn avoid_node_new(
    e: &mut Engine,
    this: Ptr<StaticAvoidNode>,
    point: Ptr,
    triangle: u16,
    radius: f32,
    cost: f32,
) -> Ptr<StaticAvoidNode> {
    typed_call!(
        FAMILY,
        0x0069_15d0,
        avoid_node_base_new(e, this, point, radius, cost)
    );
    e.set(this, StaticAvoidNode::triangle, triangle);
    this
}

// Typed from 006915d0
/// `PathingAvoidNode::PathingAvoidNode`, by its body: copies the three floats at `point` into
/// `Point1`, leaves `Point2` to its (empty) constructor `006815c0`, and stores `radius`,
/// `cost` and type 0. Returns `this`.
pub fn avoid_node_base_new(
    e: &mut Engine,
    this: Ptr<StaticAvoidNode>,
    point: Ptr,
    radius: f32,
    cost: f32,
) -> Ptr<StaticAvoidNode> {
    for word in 0..3 {
        let value = e.mem.u32(point.addr() + 4 * word);
        e.mem.set_u32(this.addr() + 4 * word, value);
    }
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.byte_add(0xc))
    );
    let base = this.at(StaticAvoidNode::base);
    e.set(base, PathingAvoidNode::radius, x87_quiet(radius));
    e.set(base, PathingAvoidNode::cost, x87_quiet(cost));
    e.set(base, PathingAvoidNode::kind, 0);
    this
}

// Typed from 00691620
/// Number of static avoid nodes of the mesh.
pub fn avoid_node_count(e: &mut Engine, this: Ptr<NavMesh>) -> u32 {
    array_size(e, this.at(NavMesh::avoid_nodes))
}

// Typed from 00691640
/// Forwards `index` to `00691750` on the mesh's static avoid nodes; returns the address of that
/// node.
pub fn avoid_node_at(e: &mut Engine, this: Ptr<NavMesh>, index: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x0069_1750,
        element_28(e, this.at(NavMesh::avoid_nodes), index)
    )
}

// Typed from 00691660
/// `NavMesh::GetStaticAvoidNodesForTri` (Xbox PDB): appends the address of every static avoid
/// node whose triangle is `triangle` to the word array `out`; true when `out` is not empty
/// afterwards.
pub fn avoid_nodes_for_triangle(
    e: &mut Engine,
    this: Ptr<NavMesh>,
    triangle: u16,
    out: Ptr<SimpleArray>,
) -> bool {
    let nodes = this.at(NavMesh::avoid_nodes);
    let count = array_size(e, nodes);
    for index in 0..count {
        let node = typed_call!(FAMILY, 0x0069_1750, element_28(e, nodes, index));
        if typed_call!(
            FAMILY,
            0x006d_f760,
            super::mark_set::index_getter_f760(e, node)
        ) == triangle
        {
            let node = typed_call!(FAMILY, 0x0069_1750, element_28(e, nodes, index));
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), node.addr());
                e.call(ARRAY_PUSH_WORD, &args![out, slot]);
            });
        }
    }
    !e.call(ARRAY_IS_EMPTY, &args![out]).bool()
}

// Typed from 006916f0
/// Constructor of the `NiTMap<unsigned short, NiPointer<ObstacleData>>` (its scalar deleting
/// destructor is `00691770`): the base constructor `006918c0` with `buckets`, then the map's
/// vtable. Returns `this`.
pub fn obstacle_map_new(
    e: &mut Engine,
    this: Ptr<NiTPointerMap>,
    buckets: u32,
) -> Ptr<NiTPointerMap> {
    e.call(MAP_BASE_CONSTRUCTOR, &args![this, buckets]);
    e.mem.set_u32(this.addr(), OBSTACLE_MAP_VTABLE);
    this
}

// Typed from 00691720
/// Constructor of the `NiTMap<unsigned short, NavMeshPOVData>` (its scalar deleting destructor
/// is `006917a0`): the base constructor `00691de0` with `buckets`, then the map's vtable.
/// Returns `this`.
pub fn pov_map_new(e: &mut Engine, this: Ptr<NiTPointerMap>, buckets: u32) -> Ptr<NiTPointerMap> {
    e.call(POV_MAP_BASE_CONSTRUCTOR, &args![this, buckets]);
    e.mem.set_u32(this.addr(), POV_MAP_VTABLE);
    this
}

// Typed from 00691750
/// Address of element `index` of a `BSSimpleArray` of 40-byte elements (the static avoid
/// nodes): `pBuffer + index * 0x28`.
pub fn element_28(e: &mut Engine, this: Ptr<SimpleArray>, index: u32) -> Ptr {
    let buffer = e.get(this, SimpleArray::data);
    Ptr::new(index.wrapping_mul(0x28).wrapping_add(buffer))
}

// Typed from 00691770
/// `NiTMap<unsigned short, NiPointer<ObstacleData>>::scalar deleting destructor` (Xbox PDB):
/// runs the destructor body (`006919a0`) and, when bit 0 of `flags` is set, frees the object.
/// Returns `this`.
pub fn obstacle_map_delete(
    e: &mut Engine,
    this: Ptr<NiTPointerMap>,
    flags: u32,
) -> Ptr<NiTPointerMap> {
    e.call(OBSTACLE_MAP_DESTRUCTOR_BODY, &args![this]);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006917a0
/// `NiTMap<unsigned short, NavMeshPOVData>::scalar deleting destructor` (Xbox PDB): runs the
/// destructor body (`00691ea0`) and, when bit 0 of `flags` is set, frees the object. Returns
/// `this`.
pub fn pov_map_delete(e: &mut Engine, this: Ptr<NiTPointerMap>, flags: u32) -> Ptr<NiTPointerMap> {
    e.call(MAP_DESTRUCTOR, &args![this]);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}
