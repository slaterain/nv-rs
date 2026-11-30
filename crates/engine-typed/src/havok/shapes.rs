//! The convex shapes' parts the collision agents ask for each pair each frame: the capsule's and the
//! sphere's bounding boxes under a transform (`getAabbImpl`), the triangle's supporting vertex, and
//! the vertices of the ids the convex agents keep (`convertVertexIdsToVerticesImpl`) for the sphere,
//! the triangle and the convex vertices shape. A vertex's fourth lane holds `0x3f000000 | id`.
//!
//! Fields as the code reads them (Xbox PDB): a convex shape's radius (+0x10); the capsule's end points
//! (+0x20, +0x30); the triangle's corners (+0x20, +0x30, +0x40) and extrusion (+0x50); the convex
//! vertices shape's rotated vertices (+0x40: blocks of three four-float rows, four vertices each).

use engine_core::ptr::Ptr;
use engine_core::sse::{addps, subps};
use engine_core::x87::x87_quiet_bits;
use engine_core::Engine;

/// The triangle's vertex index table (`011b3b4c`) and extrusion factor table (`011b3b20`), one word
/// per vertex id.
const VERTEX_INDEX_TABLE: u32 = 0x011b_3b4c;
const EXTRUSION_FACTOR_TABLE: u32 = 0x011b_3b20;

type Vec4 = [f32; 4];

fn load(e: &Engine, at: u32) -> Vec4 {
    [0u32, 4, 8, 12].map(|lane| e.mem.f32(at.wrapping_add(lane)))
}

fn store(e: &mut Engine, at: u32, v: Vec4) {
    for (lane, value) in (0u32..).zip(v) {
        e.mem.set_f32(at.wrapping_add(4 * lane), value);
    }
}

/// A vertex with the id in its fourth lane.
fn store_vertex(e: &mut Engine, at: u32, v: Vec4, id: u32) {
    store(e, at, v);
    e.mem.set_u32(at.wrapping_add(0xc), id | 0x3f00_0000);
}

/// `MAXPS`: `dst` when it is greater, else `src` (a NaN picks `src`); `MINPS` likewise.
fn max(dst: f32, src: f32) -> f32 {
    if dst > src {
        dst
    } else {
        src
    }
}

fn min(dst: f32, src: f32) -> f32 {
    if dst < src {
        dst
    } else {
        src
    }
}

/// The radius plus the tolerance, an x87 sum stored as a float.
fn margin(e: &Engine, this: u32, tolerance: f32) -> f32 {
    e.mem.f32(this.wrapping_add(0x10)) + tolerance
}

// Typed from 00d225e0
/// `hkpCapsuleShape::getAabbImpl` (Xbox PDB; `thiscall(this, &transform, tolerance, &aabb)`): both
/// end points under the transform (three rotation columns and the translation: `(y * c1 + x * c0) +
/// (z * c2 + t)`, the second end first), their lane-wise `MINPS`/`MAXPS`, widened by the radius plus
/// `tolerance`.
pub fn capsule_aabb(e: &mut Engine, this: Ptr, transform: Ptr, tolerance: f32, aabb: Ptr) {
    let at = this.addr();
    let margin = margin(e, at, tolerance);
    let columns = [0u32, 0x10, 0x20, 0x30].map(|c| load(e, transform.addr().wrapping_add(c)));
    let moved = |p: Vec4| -> Vec4 {
        core::array::from_fn(|lane| {
            (p[1] * columns[1][lane] + p[0] * columns[0][lane])
                + (p[2] * columns[2][lane] + columns[3][lane])
        })
    };
    let b = moved(load(e, at.wrapping_add(0x30)));
    let a = moved(load(e, at.wrapping_add(0x20)));
    let low: Vec4 = core::array::from_fn(|i| min(a[i], b[i]) - margin);
    let high: Vec4 = core::array::from_fn(|i| max(a[i], b[i]) + margin);
    store(e, aabb.addr(), low);
    store(e, aabb.addr().wrapping_add(0x10), high);
}

// Typed from 00cd8100
/// `hkpSphereShape::getAabbImpl` (Xbox PDB; `thiscall(this, &transform, tolerance, &aabb)`): the
/// box around the transform's translation (+0x30), widened by the radius plus `tolerance` (an x87
/// sum stored as a float; then `SUBPS`/`ADDPS` with the SSE NaN rules).
pub fn sphere_aabb(e: &mut Engine, this: Ptr, transform: Ptr, tolerance: f32, aabb: Ptr) {
    let quiet = |value: f32| f32::from_bits(x87_quiet_bits(value.to_bits()));
    let margin = [quiet(margin(e, this.addr(), tolerance)); 4];
    let centre = transform.addr().wrapping_add(0x30);
    let low = subps(load(e, centre), margin);
    store(e, aabb.addr(), low);
    // The exe loads the translation again after the first store.
    let high = addps(margin, load(e, centre));
    store(e, aabb.addr().wrapping_add(0x10), high);
}

// Typed from 00cd8080
/// `hkpSphereShape::convertVertexIdsToVerticesImpl` (Xbox PDB; `thiscall(this, ids, count,
/// &vertices)`): `count` zero vectors (the exe writes one and copies it forward with `REP MOVSD`,
/// `((count - 1) & 0x0fffffff) * 4` words); the ids are not read, nothing is written for a count of 0
/// or less.
pub fn sphere_vertices(e: &mut Engine, _this: Ptr, _ids: Ptr, count: i32, out: Ptr) {
    let last = count.wrapping_sub(1);
    if last < 0 {
        return;
    }
    let words = 4 + (last as u32 & 0x0fff_ffff) * 4;
    for word in 0..words {
        e.mem.set_u32(out.addr().wrapping_add(4 * word), 0);
    }
}

// Typed from 00d20370
/// `hkpTriangleShape::convertVertexIdsToVerticesImpl` (Xbox PDB; `thiscall(this, ids, count,
/// &vertices)`): for each 16-bit id the corner the vertex index table gives plus the extrusion times
/// the id's factor (`factor * extrusion + corner` per lane), with the id in the fourth lane.
pub fn triangle_vertices(e: &mut Engine, this: Ptr, ids: Ptr, count: i32, out: Ptr) {
    let at = this.addr();
    let extrusion = load(e, at.wrapping_add(0x50));
    for k in 0..count.max(0) as u32 {
        let id = u32::from(e.mem.u16(ids.addr().wrapping_add(2 * k)));
        let index = e.mem.u32(VERTEX_INDEX_TABLE.wrapping_add(4 * id));
        let corner = load(e, at.wrapping_add(index.wrapping_add(2) << 4));
        let factor = e.mem.f32(EXTRUSION_FACTOR_TABLE.wrapping_add(4 * id));
        let vertex = core::array::from_fn(|lane| factor * extrusion[lane] + corner[lane]);
        store_vertex(e, out.addr().wrapping_add(0x10 * k), vertex, id);
    }
}

// Typed from 00d20270
/// `hkpTriangleShape::getSupportingVertexImpl` (Xbox PDB; `thiscall(this, &direction, &vertex)`):
/// of the corners the one furthest along `direction` (each dot `(y * y' + x * x') + z * z'`; the
/// third beats the second only when the second is strictly less, the first only when the better of
/// those is strictly below it), copied out; when the direction's dot with the extrusion is above 0
/// the extrusion is added and the id raised by 3. The fourth lane holds the id.
pub fn triangle_supporting_vertex(e: &mut Engine, this: Ptr, direction: Ptr, out: Ptr) {
    let at = this.addr();
    let d = load(e, direction.addr());
    let along = |v: Vec4| (d[1] * v[1] + d[0] * v[0]) + d[2] * v[2];
    let dots = [0x20u32, 0x30, 0x40].map(|offset| along(load(e, at.wrapping_add(offset))));
    let (mut id, best) = if dots[1] < dots[2] {
        (2u32, dots[2])
    } else {
        (1, dots[1])
    };
    if best < dots[0] {
        id = 0;
    }
    let corner = at.wrapping_add(0x20 + 0x10 * id);
    for lane in 0..4u32 {
        let word = e.mem.u32(corner.wrapping_add(4 * lane));
        e.mem.set_u32(out.addr().wrapping_add(4 * lane), word);
    }
    let extrusion = load(e, at.wrapping_add(0x50));
    let toward = d[2] * extrusion[2] + (d[1] * extrusion[1] + d[0] * extrusion[0]);
    if 0.0 < toward {
        let vertex = load(e, out.addr());
        store(
            e,
            out.addr(),
            core::array::from_fn(|i| extrusion[i] + vertex[i]),
        );
        id += 3;
    }
    e.mem
        .set_u32(out.addr().wrapping_add(0xc), id | 0x3f00_0000);
}

// Typed from 00d59060
/// `hkpConvexVerticesShape::convertVertexIdsToVerticesImpl` (Xbox PDB; `thiscall(this, ids, count,
/// &vertices)`): for each 16-bit id the vertex from the rotated vertices (block `id >> 2`, lane `id &
/// 3`; x, y, z copied through the x87), with the id in the fourth lane.
pub fn convex_vertices(e: &mut Engine, this: Ptr, ids: Ptr, count: i32, out: Ptr) {
    let rotated = e.mem.u32(this.addr().wrapping_add(0x40));
    for k in 0..count.max(0) as u32 {
        let id = u32::from(e.mem.u16(ids.addr().wrapping_add(2 * k)));
        let block = rotated.wrapping_add((id >> 2).wrapping_mul(0x30));
        let to = out.addr().wrapping_add(0x10 * k);
        for axis in 0..3u32 {
            let word = e.mem.u32(block.wrapping_add(0x10 * axis + 4 * (id & 3)));
            e.mem
                .set_u32(to.wrapping_add(4 * axis), x87_quiet_bits(word));
        }
        e.mem.set_u32(to.wrapping_add(0xc), id | 0x3f00_0000);
    }
}
