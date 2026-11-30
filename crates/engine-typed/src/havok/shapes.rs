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
use engine_core::{typed_call, Engine};

use super::FAMILY;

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

/// The packed triangle strips shape's container sub-object sits at +0x10 of the shape; from the
/// container: the data (`spTriStripsData`, +0x74), the scale (`vScale`, +0x80), the radius
/// (`fRadius`, +0x90) and `m_disableWelding` (+4). The data: `uiKeyCount` +8, the triangles
/// (`paTriData`, 8 bytes each: three vertex indices) +0x14 and the vertices (`paVertData`, 12 bytes
/// each) +0x18.
const STRIPS_DATA: u32 = 0x74;
const STRIPS_SCALE: u32 = 0x80;
const STRIPS_RADIUS: u32 = 0x90;
/// `hkNormalTriangleShape`'s virtual table (`010c74ec`).
const TRIANGLE_SHAPE_VTABLE: u32 = 0x010c_74ec;

// Typed from 00ca3b10
/// `hkPackedNiTriStripsShape::isWeldingEnabled` (Xbox PDB; `thiscall` on the container sub-object,
/// a body the linker shares with twelve other slots): true when the byte at +4 is 0.
pub fn welding_enabled(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr().wrapping_add(4)) == 0
}

// Typed from 00ca39a0
/// The triangle shape's constructor (`hkNormalTriangleShape`; `thiscall(this, radius)`): the radius
/// (+0x10, through the x87), the reference count 1 (+6), no user data (+8), shape type 3 (+0xC),
/// welding info 0 (+0x14), welding type 6 (+0x16), not extruded (+0x17), the extrusion zeroed
/// (+0x50) and the virtual table. Answers `this`.
pub fn triangle_construct(e: &mut Engine, this: Ptr, radius: f32) -> Ptr {
    let me = this.addr();
    e.mem
        .set_u32(me.wrapping_add(0x10), x87_quiet_bits(radius.to_bits()));
    e.mem.set_u16(me.wrapping_add(6), 1);
    e.mem.set_u32(me.wrapping_add(8), 0);
    e.mem.set_u32(me.wrapping_add(0xc), 3);
    e.mem.set_u16(me.wrapping_add(0x14), 0);
    e.mem.set_u8(me.wrapping_add(0x16), 6);
    for lane in [0u32, 4, 8, 12] {
        e.mem.set_u32(me.wrapping_add(0x50 + lane), 0);
    }
    e.mem.set_u8(me.wrapping_add(0x17), 0);
    e.mem.set_u32(me, TRIANGLE_SHAPE_VTABLE);
    this
}

// Typed from 00ca3c40
/// `hkPackedNiTriStripsShape::getChildShape` (Xbox PDB; `thiscall(container, key, buffer)`, the
/// shape slot 0x14 of the narrow phase): 0 for a key whose triangle (its low 24 bits) is not below
/// the data's key count; otherwise a triangle shape built in `buffer` ([`triangle_construct`],
/// directly) with the triangle's three vertices (through the x87, fourth lanes zero), each scaled
/// lane by lane when the scale's first lane is not exactly 1. Answers the buffer.
pub fn strips_child_shape(e: &mut Engine, this: Ptr, key: u32, buffer: Ptr) -> Ptr {
    let container = this.addr();
    let data = e.mem.u32(container.wrapping_add(STRIPS_DATA));
    let index = key & 0x00ff_ffff;
    if index >= e.mem.u32(data.wrapping_add(8)) {
        return Ptr::new(0);
    }
    let triangle = e
        .mem
        .u32(data.wrapping_add(0x14))
        .wrapping_add(index.wrapping_mul(8));
    let out = if buffer.is_null() {
        0
    } else {
        // The radius goes through the x87 on its way to the stack.
        let radius = x87_quiet_bits(e.mem.u32(container.wrapping_add(STRIPS_RADIUS)));
        let radius = f32::from_bits(radius);
        typed_call!(FAMILY, 0x00ca_39a0, triangle_construct(e, buffer, radius)).addr()
    };
    let vertices = e.mem.u32(data.wrapping_add(0x18));
    for corner in 0..3u32 {
        let vertex_index = u32::from(e.mem.u16(triangle.wrapping_add(2 * corner)));
        let vertex = vertices.wrapping_add(vertex_index.wrapping_mul(12));
        let at = out.wrapping_add(0x20 + 0x10 * corner);
        for lane in [0u32, 4, 8] {
            let bits = x87_quiet_bits(e.mem.u32(vertex.wrapping_add(lane)));
            e.mem.set_u32(at.wrapping_add(lane), bits);
        }
        e.mem.set_u32(at.wrapping_add(12), 0);
    }
    let scale = load(e, container.wrapping_add(STRIPS_SCALE));
    if scale[0] != 1.0 {
        for corner in 0..3u32 {
            let at = out.wrapping_add(0x20 + 0x10 * corner);
            let vertex = load(e, at);
            store(
                e,
                at,
                core::array::from_fn(|lane| vertex[lane] * scale[lane]),
            );
        }
    }
    Ptr::new(out)
}

// Typed from 00d070a0
/// An empty virtual method (`thiscall(this, word, word)`, `RET 8`; in the slots at `0109650c`,
/// `0109651c`, `0109675c` and `0109676c`): does nothing.
pub fn nothing(_e: &mut Engine, _this: Ptr, _first: u32, _second: u32) {}
