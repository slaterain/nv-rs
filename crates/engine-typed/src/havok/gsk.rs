//! The convex narrow phase's GSK pieces every touching pair of convex shapes runs each frame (the
//! actors' capsules on the ground, crates, bodies in a fight): the closest point of a pair from its
//! cache (`hkpGsk::getClosestPoint`), the closest distance of a solved feature, the cache's export,
//! the cache of a shape against a triangle (`hkpGskCache::initTriangle`) and the closest points of
//! two segments (`hkLineSegmentUtil::closestLineSegLineSeg`, the capsules' core).
//!
//! The solver itself (`getClosestFeature`, `00daad40`) and the general cache set-up (`00dafcd0`)
//! stay by address. A GSK object (on the stack): the two simplices' sizes (+0, +4), the dimensions
//! (+8, +0xc), whether the cache changed (+0x14), the first simplex's vertices from +0x20 and the
//! second's from +0xe0 (16 bytes each, the id in the fourth lane's low half).

use super::{agents, shapes, FAMILY};
use crate::native::Real;
use crate::slot_target;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_quiet, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

type Vec4 = [f32; 4];

/// `hkpGsk::getClosestFeature` (Xbox PDB) and `hkpGskCache::init` (the general case).
const CLOSEST_FEATURE: u32 = 0x00da_ad40;
const CACHE_INIT: u32 = 0x00da_fcd0;
/// The shapes' slots: their dimension count (+0x2c) and supporting vertex (+0x38).
const SLOT_DIMENSIONS: u32 = 0x2c;
const SLOT_SUPPORTING_VERTEX: u32 = 0x38;

fn load(e: &Engine, at: u32) -> Vec4 {
    [0u32, 4, 8, 12].map(|lane| e.mem.f32(at.wrapping_add(lane)))
}

fn store(e: &mut Engine, at: u32, v: Vec4) {
    for (lane, value) in (0u32..).zip(v) {
        e.mem.set_f32(at.wrapping_add(4 * lane), value);
    }
}

fn copy16(e: &mut Engine, from: u32, to: u32) {
    for k in (0..16).step_by(4) {
        let w = e.mem.u32(from.wrapping_add(k));
        e.mem.set_u32(to.wrapping_add(k), w);
    }
}

fn zip(a: Vec4, b: Vec4, op: fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|l| op(a[l], b[l]))
}

/// `(y r1 + x r0) + z r2` lane by lane: a vector rotated by three rows.
fn rotated(v: Vec4, rows: &[Vec4]) -> Vec4 {
    std::array::from_fn(|l| (v[1] * rows[1][l] + v[0] * rows[0][l]) + v[2] * rows[2][l])
}

/// `(y r1 + x r0) + (z r2 + t)` lane by lane: a point under a transform.
fn placed(v: Vec4, rows: &[Vec4]) -> Vec4 {
    std::array::from_fn(|l| {
        (v[1] * rows[1][l] + v[0] * rows[0][l]) + (v[2] * rows[2][l] + rows[3][l])
    })
}

fn rows(e: &Engine, at: u32, n: u32) -> Vec<Vec4> {
    (0..n).map(|k| load(e, at.wrapping_add(0x10 * k))).collect()
}

// Typed from 00da9880
/// `hkpGsk::convertFeatureToClosestDistance` (Xbox PDB; `thiscall(this, &feature, &out)`): the
/// feature's distance (its fourth lane, an x87 copy) at +0x20 and the feature at +0; the point at
/// +0x10 is the first simplex's vertex (+0x20) when it has one vertex, else, when the second has one,
/// `distance * feature + (the second's vertex, +0xa0)` lane by lane (the feature read back from
/// `out`), else the point at +0x130.
pub fn convert_feature(e: &mut Engine, this: Ptr, feature: Ptr, out: Ptr) {
    let (t, i, o) = (this.addr(), feature.addr(), out.addr());
    let distance = x87_quiet(e.mem.f32(i.wrapping_add(0xc)));
    e.mem.set_f32(o.wrapping_add(0x20), distance);
    copy16(e, i, o);
    if e.mem.u32(t) == 1 {
        copy16(e, t.wrapping_add(0x20), o.wrapping_add(0x10));
    } else if e.mem.u32(t.wrapping_add(4)) == 1 {
        let w = e.mem.f32(i.wrapping_add(0xc));
        let (normal, vertex) = (load(e, o), load(e, t.wrapping_add(0xa0)));
        let moved: Vec4 = std::array::from_fn(|l| w * normal[l] + vertex[l]);
        store(e, o.wrapping_add(0x10), moved);
    } else {
        copy16(e, t.wrapping_add(0x130), o.wrapping_add(0x10));
    }
}

/// One simplex's ids (16 bytes apart from `ids`) in the exe's sorting network: the largest first,
/// then the other two (swapped back when one swap was made).
fn sorted(e: &Engine, ids: u32, count: i32) -> (u16, u16, u16) {
    let x0 = e.mem.u16(ids);
    if count < 2 {
        return (x0, 0, 0);
    }
    let x1 = e.mem.u16(ids.wrapping_add(0x10));
    let (mut first, mut second, mut swaps) = if x1 > x0 { (x1, x0, 1) } else { (x0, x1, 0) };
    let mut third = 0;
    if count > 2 {
        let x2 = e.mem.u16(ids.wrapping_add(0x20));
        third = x2;
        if x2 > first {
            third = first;
            first = x2;
            swaps += 1;
        }
        if swaps == 1 {
            std::mem::swap(&mut third, &mut second);
        }
    }
    (first, second, third)
}

// Typed from 00da9790
/// `hkpGsk::exitAndExportCacheImpl` (Xbox PDB; `thiscall(this, &cache)`): the two simplices' sizes
/// as bytes (+8, +9), then each simplex's 16-bit ids (the first's from +0x2c, the second's from
/// +0xec) in [`sorted`] order, the second's after the first's.
pub fn export_cache(e: &mut Engine, this: Ptr, cache: Ptr) {
    let (t, out) = (this.addr(), cache.addr());
    let first = e.mem.u32(t) as i32;
    let second = e.mem.u32(t.wrapping_add(4)) as i32;
    e.mem.set_u8(out.wrapping_add(8), first.to_le_bytes()[0]);
    e.mem.set_u8(out.wrapping_add(9), second.to_le_bytes()[0]);
    for (ids, count, base) in [
        (t.wrapping_add(0x2c), first, out),
        (
            t.wrapping_add(0xec),
            second,
            out.wrapping_add((first as u32).wrapping_mul(2)),
        ),
    ] {
        let (a, b, c) = sorted(e, ids, count);
        if count >= 2 {
            if count > 2 {
                e.mem.set_u16(base.wrapping_add(4), c);
            }
            e.mem.set_u16(base.wrapping_add(2), b);
        }
        e.mem.set_u16(base, a);
    }
}

// Typed from 00dabca0
/// `hkpGsk::getClosestPoint` (Xbox PDB; `cdecl(&record, &cache, &normal, &point)`, the record
/// `(transform, motion, shape A, shape B, limit)`): a GSK object (in a 0x400-byte local) from the
/// cache's sizes and dimensions, both shapes' vertices of the cache's ids (slot 0x3c, the known
/// shapes directly), the solver, the cache exported when it changed. The normal is the solver's
/// vector rotated by the motion with the gap (distance less both radii, the x87 steps at the thread's
/// precision, stored) in its fourth lane; 1 unless the limit is above the gap. Else the point: the
/// vector times `radius B - distance` (or `radius B` when the second simplex has one vertex) plus the
/// nearer simplex's vertex, placed by the motion; 0.
pub fn closest_point(e: &mut Engine, record: Ptr, cache: Ptr, normal: Ptr, point: Ptr) -> u32 {
    let (r, c) = (record.addr(), cache.addr());
    let shape_b = e.mem.u32(r.wrapping_add(0xc));
    let shape_a = e.mem.u32(r.wrapping_add(8));
    e.with_stack(0x400, |e, frame| {
        let x = frame.addr();
        let (result, object) = (x.wrapping_add(0x10), x.wrapping_add(0x20));
        let count_a = u32::from(e.mem.u8(c.wrapping_add(8)));
        let count_b = u32::from(e.mem.u8(c.wrapping_add(9)));
        let flags = u32::from(e.mem.u8(c.wrapping_add(0xa)));
        e.mem.set_u32(object.wrapping_add(0x14), 0);
        e.mem.set_u32(object.wrapping_add(0x10), 0);
        e.mem.set_u32(object, count_a);
        e.mem.set_u32(object.wrapping_add(4), count_b);
        e.mem.set_u32(object.wrapping_add(8), flags & 0xf);
        e.mem.set_u32(object.wrapping_add(0xc), flags >> 4);
        agents::shape_vertices(e, shape_a, c, count_a, x.wrapping_add(0x40));
        let second = e.mem.u32(object.wrapping_add(4));
        let first = e.mem.u32(object);
        let ids = c.wrapping_add(first.wrapping_mul(2));
        agents::shape_vertices(e, shape_b, ids, second, x.wrapping_add(0x100));
        let transform = e.mem.u32(r);
        e.call(
            CLOSEST_FEATURE,
            &args![object, shape_a, shape_b, transform, result],
        );
        if e.mem.u32(object.wrapping_add(0x14)) != 0 {
            let (o, cache) = (Ptr::new(object), Ptr::new(c));
            typed_call!(FAMILY, 0x00da_9790, export_cache(e, o, cache));
        }
        let motion = e.mem.u32(r.wrapping_add(4));
        let distance = x87_quiet_bits(e.mem.u32(result.wrapping_add(0xc)));
        let vector = load(e, result);
        let turn = rows(e, motion, 3);
        let radius_a = e.mem.u32(shape_a.wrapping_add(0x10));
        let radius_b = e.mem.u32(shape_b.wrapping_add(0x10));
        let gap = f32::from_bits(at_precision!((R::load(distance)
            - R::load(radius_a)
            - R::load(radius_b))
        .store()));
        store(e, normal.addr(), rotated(vector, &turn));
        e.mem.set_f32(normal.addr().wrapping_add(0xc), gap);
        let limit = e.mem.f32(r.wrapping_add(0x10));
        if limit.partial_cmp(&gap) != Some(std::cmp::Ordering::Greater) {
            return 1;
        }
        let (radius_b, distance) = (f32::from_bits(radius_b), f32::from_bits(distance));
        let (factor, vertex) = if e.mem.u32(object) == 1 {
            (radius_b - distance, x.wrapping_add(0x40))
        } else if e.mem.u32(object.wrapping_add(4)) == 1 {
            (x87_quiet(radius_b), x.wrapping_add(0xc0))
        } else {
            (radius_b - distance, x.wrapping_add(0x150))
        };
        let near = load(e, vertex);
        let moved: Vec4 = std::array::from_fn(|l| factor * vector[l] + near[l]);
        let motion = e.mem.u32(r.wrapping_add(4));
        let place = rows(e, motion, 4);
        store(e, point.addr(), placed(moved, &place));
        0
    })
}

/// A shape's supporting vertex in `direction` into `out` (slot 0x38): the triangle's and the convex
/// vertices shape's directly.
fn supporting_vertex(e: &mut Engine, shape: u32, direction: u32, out: u32) {
    let (this, d, o) = (Ptr::new(shape), Ptr::new(direction), Ptr::new(out));
    match slot_target(e, shape, SLOT_SUPPORTING_VERTEX) {
        0x00d2_0270 => {
            typed_call!(
                FAMILY,
                0x00d2_0270,
                shapes::triangle_supporting_vertex(e, this, d, o)
            );
        }
        0x00d5_8ee0 => {
            typed_call!(
                FAMILY,
                0x00d5_8ee0,
                shapes::convex_supporting_vertex(e, this, d, o)
            );
        }
        _ => {
            e.vcall(shape, SLOT_SUPPORTING_VERTEX, &args![direction, out]);
        }
    }
}

// Typed from 00dafe70
/// `hkpGskCache::initTriangle` (Xbox PDB; `thiscall(this, shape A, &triangle, &transform)`): the
/// general set-up (`00dafcd0`) when the triangle's byte +0x17 is set. Else the triangle's ids 0, 1,
/// 2; its corners (+0x20, +0x30, +0x40, last to first) under the transform; their normal `(p1 - p0) x
/// (p2 - p1)` turned to the side of A's vertex of its id (slot 0x3c, into a 128-byte local) and A's
/// supporting vertex that way (slot 0x38), whose id is A's; dimensions 1 and 3, A's dimension count
/// (above 3 as 15) under a high nibble of 3, no flags.
pub fn init_triangle(e: &mut Engine, this: Ptr, shape_a: Ptr, triangle: Ptr, transform: Ptr) {
    let (t, a, tri) = (this.addr(), shape_a.addr(), triangle.addr());
    if e.mem.u8(tri.wrapping_add(0x17)) != 0 {
        e.call(CACHE_INIT, &args![t, a, tri, transform]);
        return;
    }
    for (k, id) in [(2u32, 0u16), (4, 1), (6, 2)] {
        e.mem.set_u16(t.wrapping_add(k), id);
    }
    let place = rows(e, transform.addr(), 4);
    let mut points = [[0.0f32; 4]; 3];
    for k in (0..3).rev() {
        let corner = load(e, tri.wrapping_add([0x20u32, 0x30, 0x40][k]));
        points[k] = placed(corner, &place);
    }
    let [p0, p1, p2] = points;
    let u = zip(p1, p0, |x, y| x - y);
    let v = zip(p2, p1, |x, y| x - y);
    #[allow(clippy::eq_op)] // the exe computes the fourth lane too (0, or a NaN)
    let normal = [
        v[2] * u[1] - v[1] * u[2],
        v[0] * u[2] - v[2] * u[0],
        v[1] * u[0] - v[0] * u[1],
        v[3] * u[3] - v[3] * u[3],
    ];
    e.with_stack(0x80, |e, frame| {
        let base = frame.addr();
        let (support, vertex, direction) = (base + 0x20, base + 0x30, base + 0x40);
        agents::shape_vertices(e, a, t.wrapping_add(2), 1, vertex);
        let offset = zip(load(e, vertex), p0, |x, y| x - y);
        let products = zip(offset, normal, |x, y| x * y);
        let dot = products[2] + (products[1] + products[0]);
        let sign = dot.to_bits() & 0x8000_0000;
        store(
            e,
            direction,
            normal.map(|l| f32::from_bits(l.to_bits() ^ sign)),
        );
        supporting_vertex(e, a, direction, support);
        let id = e.mem.u16(support + 0xc);
        e.mem.set_u16(t, id);
    });
    e.mem.set_u8(t.wrapping_add(8), 1);
    e.mem.set_u8(t.wrapping_add(9), 3);
    let dims = e.vcall(a, SLOT_DIMENSIONS, &args![]).u32() as i32;
    let dims = if dims > 3 { 0xf } else { dims };
    e.mem
        .set_u8(t.wrapping_add(0xa), (dims.to_le_bytes()[0] & 0xf) | 0x30);
    e.mem.set_u8(t.wrapping_add(0xb), 0);
}

/// `x . y` over three lanes as the exe sums them: `z + (y + x)`.
fn dot3(a: Vec4, b: Vec4) -> f32 {
    let p = zip(a, b, |x, y| x * y);
    p[2] + (p[1] + p[0])
}

// Typed from 00d22e40
/// `hkLineSegmentUtil::closestLineSegLineSeg` (Xbox PDB; `cdecl(&a, &u, &c, &v, &out)`): the closest
/// points of `a + s u` and `c + t v` (`s`, `t` in 0..1). The dot products are SSE; the parameters
/// x87 at the thread's precision, each stored as a float where the exe stores it. Writes the point
/// on the first segment (+0), the vector from the second's point to it (+0x10) and its squared
/// length (+0x20); answers which parameters were clamped: bit 0 `s = 1`, bit 1 `s = 0`, bit 2 `t =
/// 1`, bit 3 `t = 0`.
pub fn closest_segments(e: &mut Engine, a: Ptr, u: Ptr, c: Ptr, v: Ptr, out: Ptr) -> u32 {
    let (a, u) = (load(e, a.addr()), load(e, u.addr()));
    let (c, v) = (load(e, c.addr()), load(e, v.addr()));
    let r = zip(c, a, |x, y| x - y);
    let (uv, ur, vr) = (dot3(v, u), dot3(u, r), dot3(v, r));
    let (uu, vv) = (dot3(u, u), dot3(v, v));
    let (s, t, status) = at_precision!(segment_parameters::<R>(uv, ur, vr, uu, vv));
    let on_a: Vec4 = std::array::from_fn(|l| s * u[l] + a[l]);
    let on_b: Vec4 = std::array::from_fn(|l| t * v[l] + c[l]);
    let difference = zip(on_a, on_b, |x, y| x - y);
    store(e, out.addr(), on_a);
    store(e, out.addr().wrapping_add(0x10), difference);
    let squared = dot3(difference, difference);
    e.mem
        .set_f32(out.addr().wrapping_add(0x20), x87_quiet(squared));
    status
}

/// The parameters `(s, t)` and the clamp bits of [`closest_segments`] at precision `R`.
#[allow(clippy::neg_cmp_op_on_partial_ord)]
fn segment_parameters<R: Real>(uv: f32, ur: f32, vr: f32, uu: f32, vv: f32) -> (f32, f32, u32) {
    let w = |x: f32| R::load(x.to_bits());
    let stored = |x: R| f32::from_bits(x.store());
    let determinant = stored(w(uu) * w(vv) - w(uv) * w(uv));
    let denominator = x87_quiet(f32::from_bits(determinant.to_bits() & 0x7fff_ffff));
    let numerator = stored(w(ur) * w(vv) - w(vr) * w(uv));
    let (den, num) = (w(denominator), w(numerator));
    let mut status;
    let mut s;
    if !(num * den >= den * den) {
        if numerator <= 0.0 {
            s = 0.0;
            status = 2;
        } else {
            // The double 2^-20 (`010cb420`).
            let tiny = R::narrow(f64::from_bits(0x3eb0_0000_0000_0000));
            let scaled = stored((w(uu) * w(vv) + w(uv) * w(uv)) * tiny);
            if scaled < denominator {
                s = stored(num / den);
                status = 0;
            } else {
                s = 1.0;
                status = 1;
            }
        }
    } else {
        s = 1.0;
        status = 1;
    }
    let along = stored(w(uv) * w(s) - w(vr));
    let t;
    let mut clamped = true;
    if along >= vv {
        status = 4;
        t = 1.0;
    } else if along <= 0.0 {
        status = 8;
        t = 0.0;
    } else {
        t = stored(w(along) / w(vv));
        clamped = false;
    }
    if clamped {
        let projected = stored(w(uv) * w(t) + w(ur));
        if projected <= 0.0 {
            status |= 2;
            s = 0.0;
        } else if uu <= projected {
            status |= 1;
            s = 1.0;
        } else {
            s = stored(w(projected) / w(uu));
        }
    }
    (s, t, status)
}
