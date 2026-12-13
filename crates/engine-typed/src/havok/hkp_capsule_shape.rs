//! `hkpCapsuleShape`: the capsule's collision sphere count, content statistics, supporting
//! vertex, vertex-id conversion, centre, first vertex, collision spheres and constructor; the
//! closest point on a segment; the closest-points wrapper; and the shape's ray cast.
//!
//! The capsule is two end points `m_vertexA` (+0x20) and `m_vertexB` (+0x30), the `w` lane of
//! each holding the radius, and `m_radius` (+0x10). The vector maths is SSE (`f32` lane by
//! lane); the x87 steps are computed in `f64` and rounded where the exe stores a `float`.

use super::sdk;
use super::FAMILY;
use crate::native::to_float;
use engine_core::ptr::Ptr;
use engine_core::sse;
use engine_core::x87::{rsqrt_estimate, x87_div, x87_load32, x87_quiet, x87_store32};
use engine_core::{args, typed_call, Engine};

/// `m_vertexA` and `m_vertexB` of the shape.
const VERTEX_A: u32 = 0x20;
const VERTEX_B: u32 = 0x30;
/// `m_radius`.
const RADIUS: u32 = 0x10;

/// `hkReferencedObject::calcContentStatistics` (`this`, collector, class).
const REFERENCED_OBJECT_CALC_CONTENT_STATISTICS: u32 = 0x00c9_0360;
/// The `hkClass` the capsule passes to it.
const CAPSULE_CLASS: u32 = 0x0126_8940;
/// The closest-points helper `00d22700` calls (`00d231b0`, cdecl, five words: two points, two
/// directions and a 0x30-byte result).
const CLOSEST_POINTS: u32 = 0x00d2_31b0;
/// `hkpSphereUtil::castRayUtil` (cdecl `(result, radius, rays, output)`, returns the result
/// pointer).
const SPHERE_CAST_RAY_UTIL: u32 = 0x00cd_85c0;
/// The CRT square root (`00ec6040`, argument in ST0).
const X87_SQRT: u32 = 0x00ec_6040;
/// Profiling labels: `"TtrcCapsule"` and `"Et"`.
const PROFILE_BEGIN_CAPSULE: u32 = 0x010c_e2a4;
const PROFILE_END: u32 = 0x010c_41f8;
/// `float` constants: 0.5, 0.0, 3.0 (the `RSQRTSS` refinement), -1.0 and the epsilon `2^-23`.
const HALF: u32 = 0x0101_6248;
const ZERO: u32 = 0x0101_1d78;
const THREE: u32 = 0x0101_7718;
const MINUS_ONE: u32 = 0x0101_2054;
const EPSILON: u32 = 0x0104_da4c;
/// Vector constants: four 1.0 and four 0.0.
const ONES: u32 = 0x010e_c7f0;
const ZEROS: u32 = 0x010c_7160;

/// `hkpShapeRayCastInput`: `m_from` +0x00, `m_to` +0x10.
const RAY_FROM: u32 = 0x00;
const RAY_TO: u32 = 0x10;
/// `hkpShapeRayCastOutput`: `m_normal` +0x00, `m_hitFraction` +0x10, `m_extraInfo` +0x14,
/// `m_shapeKeys` +0x20, `m_shapeKeyIndex` +0x40.
const OUT_NORMAL: u32 = 0x00;
const OUT_HIT_FRACTION: u32 = 0x10;
const OUT_EXTRA_INFO: u32 = 0x14;
const OUT_SHAPE_KEYS: u32 = 0x20;
const OUT_SHAPE_KEY_INDEX: u32 = 0x40;

type Vec4 = sdk::Lanes;

fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    sdk::load4(e, addr)
}

fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    sdk::store4(e, addr, v);
}

/// A 16-byte copy (`MOVAPS` load and store), bit for bit.
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}

fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}

/// `z + (y + x)`: the `SHUFPS`/`ADDSS` sum of the first three lanes.
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

fn dot3(a: Vec4, b: Vec4) -> f32 {
    sum3(zip_with(a, b, |x, y| x * y))
}

/// The `RSQRTSS` estimate refined once, with the `CMPEQSS`/`ANDNPS` zero guard:
/// `(half * r) * (three - (sum * r) * r)`, `+0.0` when `sum == zero`.
fn inverse_length(e: &Engine, sum: f32) -> f32 {
    let zero: f32 = e.global(ZERO);
    let three: f32 = e.global(THREE);
    let half: f32 = e.global(HALF);
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let value = (half * estimate) * step;
    if sum == zero {
        0.0
    } else {
        value
    }
}

/// `(1 - fraction) * start + end * fraction` in every lane, the `SUBPS`, `MULPS`, `ADDPS`
/// sequence the interpolations use.
fn interpolate(ones: Vec4, start: Vec4, end: Vec4, fraction: f32) -> Vec4 {
    std::array::from_fn(|lane| (ones[lane] - fraction) * start[lane] + end[lane] * fraction)
}

// Typed from 00d22350
/// `hkpCapsuleShape::getNumCollisionSpheresImpl` (Xbox PDB): 2.
pub fn get_num_collision_spheres_impl(_e: &mut Engine, _this: Ptr) -> u32 {
    2
}

// Typed from 00d22360
/// `hkpCapsuleShape::calcContentStatistics` (Xbox PDB): tail-calls
/// `hkReferencedObject::calcContentStatistics` with the collector and the capsule's own
/// `hkClass` (`01268940`) in place of the second argument, which it never reads.
pub fn calc_content_statistics(e: &mut Engine, this: Ptr, collector: u32, _unused_1: u32) {
    e.call(
        REFERENCED_OBJECT_CALC_CONTENT_STATISTICS,
        &args![this, collector, CAPSULE_CLASS],
    );
}

// Typed from 00d22370
/// `hkpCapsuleShape::getSupportingVertexImpl` (Xbox PDB): writes the end point that lies
/// further along `direction` into `out`, its `w` lane holding the vertex id as a float with
/// the bits `0x3f000000 | id` (id 0 for `m_vertexA`, 0x10 for `m_vertexB`). `m_vertexA` is
/// chosen when `(B - A) . direction` is below zero; zero and NaN choose `m_vertexB`.
pub fn get_supporting_vertex_impl(e: &mut Engine, this: Ptr, direction: Ptr, out: Ptr) {
    let a = load_vec(e, this.addr() + VERTEX_A);
    let b = load_vec(e, this.addr() + VERTEX_B);
    let d = load_vec(e, direction.addr());
    let along = dot3(zip_with(b, a, |p, q| p - q), d);
    // `FLDZ; FCOMP [sum]; TEST AH,0x41; JNZ`: B unless 0 > sum.
    if 0.0 > along {
        copy_vec(e, this.addr() + VERTEX_A, out.addr());
        e.mem.set_u32(out.addr() + 0xc, 0x3f00_0000);
    } else {
        copy_vec(e, this.addr() + VERTEX_B, out.addr());
        e.mem.set_u32(out.addr() + 0xc, 0x3f00_0010);
    }
}

// Typed from 00d223f0
/// `hkpCapsuleShape::convertVertexIdsToVerticesImpl` (Xbox PDB): for each of `count` 16-bit
/// vertex ids, writes the 16-byte vector at `this + 0x20 + id` to `out` and replaces its `w`
/// lane by the bits `0x3f000000 | id`.
pub fn convert_vertex_ids_to_vertices_impl(
    e: &mut Engine,
    this: Ptr,
    ids: Ptr,
    count: i32,
    out: Ptr,
) {
    let mut id_address = ids.addr();
    let mut out_address = out.addr();
    for _ in 0..count.max(0) {
        let id = e.mem.u16(id_address) as u32;
        copy_vec(e, this.addr() + VERTEX_A + id, out_address);
        e.mem.set_u32(out_address + 0xc, id | 0x3f00_0000);
        out_address = out_address.wrapping_add(0x10);
        id_address = id_address.wrapping_add(2);
    }
}

// Typed from 00d22440
/// `hkpCapsuleShape::getCentreImpl` (Xbox PDB): `0.5 * (B + A)` in every lane.
pub fn get_centre_impl(e: &mut Engine, this: Ptr, out: Ptr) {
    let a = load_vec(e, this.addr() + VERTEX_A);
    let b = load_vec(e, this.addr() + VERTEX_B);
    let half: f32 = e.global(HALF);
    let sum = zip_with(b, a, |p, q| p + q);
    store_vec(e, out.addr(), sum.map(|lane| half * lane));
}

// Typed from 00d22480
/// `hkpCapsuleShape::getFirstVertex` (Xbox PDB): copies `m_vertexB`.
pub fn get_first_vertex(e: &mut Engine, this: Ptr, out: Ptr) {
    copy_vec(e, this.addr() + VERTEX_B, out.addr());
}

// Typed from 00d224a0
/// `hkpCapsuleShape::getCollisionSpheresImpl` (Xbox PDB): copies `m_vertexA` then
/// `m_vertexB` (the two collision spheres) to `out`. Answers `out` (the `const hkSphere*` of
/// the Xbox PDB signature; `EAX` is `out` at the RET 00d224bb): hkpConvexTransformShape's
/// getCollisionSpheresImpl reads it through its child shape's slot +0x30.
pub fn get_collision_spheres_impl(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    copy_vec(e, this.addr() + VERTEX_A, out.addr());
    copy_vec(e, this.addr() + VERTEX_B, out.addr() + 0x10);
    out
}

// Typed from 00d224c0
/// The closest point to `point` on the segment from `a` to `b` (all four-lane vectors, cdecl;
/// no Xbox PDB name). With `t = -((a - point) . (b - a))` and `l = (b - a) . (b - a)`: `a` when
/// `t <= 0`, `b` when `l <= t`, else `a + (t / l) * (b - a)`. NaN takes the last case.
pub fn closest_point_on_segment(e: &mut Engine, point: Ptr, a: Ptr, b: Ptr, out: Ptr) {
    // The SSE arithmetic with its NaN rules (the destination operand first).
    let dot = |x: Vec4, y: Vec4| {
        let products = sse::mulps(x, y);
        sse::add(products[2], sse::add(products[1], products[0]))
    };
    let p = load_vec(e, point.addr());
    let a_vec = load_vec(e, a.addr());
    let b_vec = load_vec(e, b.addr());
    let d = sse::subps(b_vec, a_vec);
    let to_a = sse::subps(a_vec, p);
    // `FLD; FCHS; FSTP [float]`: the negation goes through x87.
    let t = x87_quiet(-dot(to_a, d));
    let l = dot(d, d);
    // `FCOM` against 0: the flag test falls through when `t < 0` or `t == 0`.
    if t <= 0.0 {
        store_vec(e, out.addr(), a_vec);
        return;
    }
    // `FCOM` of `l` against `t`: falls through when `l <= t`.
    if l <= t {
        store_vec(e, out.addr(), b_vec);
        return;
    }
    // `FDIVP` of the two loaded floats (the x87 choice of NaN), then `MULPS` with the
    // splatted quotient and `ADDPS` of `a`.
    let q = f32::from_bits(x87_store32(x87_div(f64::from(t), x87_load32(l.to_bits()))));
    store_vec(e, out.addr(), sse::addps(sse::mulps([q; 4], d), a_vec));
}

// Typed from 00d22590
/// `hkpCapsuleShape::hkpCapsuleShape` (Xbox PDB): sets the reference count to 1, `m_userData`
/// to 0, `m_type` to 5 and the vtable, copies the end points `vertex_a` and `vertex_b` and
/// stores `radius` in `m_radius` and in the `w` lanes of both. Returns `this`.
pub fn construct(e: &mut Engine, this: Ptr, vertex_a: Ptr, vertex_b: Ptr, radius: f32) -> Ptr {
    let radius = x87_quiet(radius);
    let me = this.addr();
    e.mem.set_f32(me + RADIUS, radius);
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me + 8, 0);
    e.mem.set_u32(me + 0xc, 5);
    e.mem.set_u32(me, 0x010c_e25c);
    copy_vec(e, vertex_a.addr(), me + VERTEX_A);
    copy_vec(e, vertex_b.addr(), me + VERTEX_B);
    e.mem.set_f32(me + VERTEX_A + 0xc, radius);
    e.mem.set_f32(me + VERTEX_B + 0xc, radius);
    this
}

// Typed from 00d22700
/// A cdecl wrapper of the closest-points helper `00d231b0` (no Xbox PDB name): runs it on the
/// four inputs and distributes its 0x30-byte result: the floats at +0, +4 and +8 go to
/// `out_0`, `out_1` and `out_2` (through x87, which quiets signalling NaNs), the vectors at
/// +0x10 and +0x20 to `out_vec_a` and `out_vec_b`.
#[allow(clippy::too_many_arguments)]
pub fn closest_points_wrapper(
    e: &mut Engine,
    in_1: Ptr,
    in_2: Ptr,
    in_3: Ptr,
    in_4: Ptr,
    out_0: Ptr,
    out_1: Ptr,
    out_2: Ptr,
    out_vec_a: Ptr,
    out_vec_b: Ptr,
) {
    e.with_stack(0x30, |e, result| {
        e.call(CLOSEST_POINTS, &args![in_1, in_2, in_3, in_4, result]);
        copy_vec(e, result.addr() + 0x10, out_vec_a.addr());
        copy_vec(e, result.addr() + 0x20, out_vec_b.addr());
        let second = x87_quiet(e.mem.f32(result.addr() + 4));
        e.mem.set_f32(out_1.addr(), second);
        let third = x87_quiet(e.mem.f32(result.addr() + 8));
        e.mem.set_f32(out_2.addr(), third);
        let first = x87_quiet(e.mem.f32(result.addr()));
        e.mem.set_f32(out_0.addr(), first);
    });
}

// Typed from 00d22760
/// `hkpCapsuleShape::castRayImpl` (Xbox PDB): casts the ray `input` (`hkpShapeRayCastInput`:
/// `m_from`, `m_to`) against the capsule and updates `output` (`hkpShapeRayCastOutput`) when
/// it hits closer than `output.m_hitFraction`. Writes the hit flag (`hkBool`) to `result` and
/// returns `result`; a profiling record `"TtrcCapsule"` is written first and `"Et"` last.
///
/// A ray that starts inside the capsule (`r*r > |from - closest|^2`) misses. Otherwise the
/// closest points between the ray and the capsule axis (`00d22700`) give the entry fraction
/// on the infinite cylinder; when it lies within the segment the hit is on the cylinder
/// (`m_extraInfo` 2), else the end cap is tested with `hkpSphereUtil::castRayUtil` on the
/// nearer end point (`m_extraInfo` 0 or 1). The normal is normalised with the refined
/// `RSQRTSS`; the shape key slot `m_shapeKeyIndex` is set to -1.
pub fn cast_ray_impl(e: &mut Engine, this: Ptr, result: Ptr, input: Ptr, output: Ptr) -> Ptr {
    sdk::monitor_record(e, PROFILE_BEGIN_CAPSULE);
    let hit = e.with_stack(0x90, |e, scratch| {
        cast_ray_against_capsule(e, this, input, output, scratch)
    });
    e.mem.set_u8(result.addr(), hit as u8);
    sdk::monitor_record(e, PROFILE_END);
    result
}

/// The body of `castRayImpl`; `scratch` is 0x90 bytes of the function's stack locals.
fn cast_ray_against_capsule(
    e: &mut Engine,
    this: Ptr,
    input: Ptr,
    output: Ptr,
    scratch: Ptr,
) -> bool {
    let me = this.addr();
    let out = output.addr();
    let from_address = input.addr() + RAY_FROM;
    let to_address = input.addr() + RAY_TO;
    let closest_address = scratch.addr();
    let ray_direction_address = scratch.addr() + 0x10;
    let axis_direction_address = scratch.addr() + 0x20;
    let distance_address = scratch.addr() + 0x30;
    let parameter_address = scratch.addr() + 0x34;
    let vector_a_address = scratch.addr() + 0x40;
    let vector_b_address = scratch.addr() + 0x50;
    let rays_address = scratch.addr() + 0x60;
    let flag_address = scratch.addr() + 0x88;

    let ptr = Ptr::<()>::new;
    typed_call!(
        FAMILY,
        0x00d2_24c0,
        closest_point_on_segment(
            e,
            ptr(from_address),
            ptr(me + VERTEX_A),
            ptr(me + VERTEX_B),
            ptr(closest_address),
        )
    );
    let radius = e.mem.f32(me + RADIUS);
    let from = load_vec(e, from_address);
    let to = load_vec(e, to_address);
    let closest = load_vec(e, closest_address);
    let offset = zip_with(from, closest, |p, q| p - q);
    let start_distance_squared = dot3(offset, offset);
    // `r*r` is formed in x87 and stored as a `float`.
    let radius_squared = to_float(f64::from(radius) * f64::from(radius));
    if radius_squared > start_distance_squared {
        return false;
    }

    let a = load_vec(e, me + VERTEX_A);
    let b = load_vec(e, me + VERTEX_B);
    let ray_direction = zip_with(to, from, |p, q| p - q);
    let axis_direction = zip_with(b, a, |p, q| p - q);
    store_vec(e, ray_direction_address, ray_direction);
    store_vec(e, axis_direction_address, axis_direction);
    typed_call!(
        FAMILY,
        0x00d2_2700,
        closest_points_wrapper(
            e,
            ptr(from_address),
            ptr(ray_direction_address),
            ptr(me + VERTEX_A),
            ptr(axis_direction_address),
            ptr(distance_address),
            ptr(parameter_address),
            ptr(scratch.addr() + 0x38),
            ptr(vector_a_address),
            ptr(vector_b_address),
        )
    );
    let distance_squared = x87_quiet(e.mem.f32(distance_address));
    if radius_squared < distance_squared {
        return false;
    }

    // The unit axis and the axis length (zero for a degenerate capsule).
    let axis_length_squared = dot3(axis_direction, axis_direction);
    let epsilon: f32 = e.global(EPSILON);
    let (axis, axis_length) = if epsilon < axis_length_squared {
        let inverse = inverse_length(e, axis_length_squared);
        (
            axis_direction.map(|lane| inverse * lane),
            x87_quiet(axis_length_squared * inverse),
        )
    } else {
        ([0.0; 4], 0.0)
    };

    // The ray direction without its part along the axis, and the fraction where the ray
    // enters the infinite cylinder (-1.0 when it has none).
    let along_axis = dot3(ray_direction, axis);
    let zero_lane: f32 = e.global(ZEROS);
    let factor = zero_lane - along_axis;
    let perpendicular = zip_with(axis, ray_direction, |u, d| factor * u + d);
    let perpendicular_squared = x87_quiet(dot3(perpendicular, perpendicular));
    let entry = if perpendicular_squared == 0.0 {
        e.global::<f32>(MINUS_ONE)
    } else {
        let parameter = f64::from(x87_quiet(e.mem.f32(parameter_address)));
        let quotient = to_float(
            (f64::from(radius) * f64::from(radius) - f64::from(distance_squared))
                / f64::from(perpendicular_squared),
        );
        let root = to_float(e.call(X87_SQRT, &args![f64::from(quotient)]).f64());
        to_float(parameter - f64::from(root))
    };
    // A hit has to be nearer than the one already in the output.
    if e.mem.f32(out + OUT_HIT_FRACTION) <= entry {
        return false;
    }

    let ones = load_vec(e, ONES);
    let point = interpolate(ones, from, to, entry);
    let a_along = x87_quiet(dot3(a, axis));
    let point_along = x87_quiet(dot3(point, axis));
    let height = to_float(f64::from(point_along) - f64::from(a_along));
    if entry >= 0.0 && height > 0.0 && height < axis_length {
        // The ray enters the cylinder part between the end points.
        let fraction = to_float(f64::from(height) / f64::from(axis_length));
        e.mem.set_f32(out + OUT_HIT_FRACTION, x87_quiet(entry));
        let on_axis = interpolate(ones, a, b, fraction);
        let normal = zip_with(point, on_axis, |p, q| p - q);
        let inverse = inverse_length(e, dot3(normal, normal));
        let key_index = e.mem.u32(out + OUT_SHAPE_KEY_INDEX);
        store_vec(e, out + OUT_NORMAL, normal.map(|lane| inverse * lane));
        e.mem.set_u32(out + OUT_EXTRA_INFO, 2);
        e.mem.set_u32(
            out.wrapping_add(key_index.wrapping_mul(4))
                .wrapping_add(OUT_SHAPE_KEYS),
            0xffff_ffff,
        );
        return true;
    }

    // Beyond an end point, or entering before the ray's start.
    let from_along = x87_quiet(dot3(from, axis));
    let gap = to_float(f64::from(from_along) - f64::from(a_along));
    let cap_fraction = to_float(f64::from(gap) / f64::from(axis_length));
    let from_on_axis = zip_with(from, interpolate(ones, a, b, cap_fraction), |p, q| p - q);
    if entry < 0.0 {
        let distance_from_axis = x87_quiet(dot3(from_on_axis, from_on_axis));
        if radius_squared < distance_from_axis {
            return false;
        }
    }
    // The end point that the ray passes: `m_vertexA` when the point is not above it along
    // the axis, else `m_vertexB`.
    let end: u32 = if height <= 0.0 { 0 } else { 1 };
    let end_point = load_vec(e, me + 0x10 * (end + 2));
    store_vec(e, rays_address, zip_with(from, end_point, |p, q| p - q));
    store_vec(
        e,
        rays_address + 0x10,
        zip_with(to, end_point, |p, q| p - q),
    );
    // Two words after the rays are cleared as well (never read here).
    e.mem.set_u32(rays_address + 0x20, 0);
    e.mem.set_u32(rays_address + 0x24, 0);
    let flag = e
        .call(
            SPHERE_CAST_RAY_UTIL,
            &args![flag_address, x87_quiet(radius), rays_address, output],
        )
        .u32();
    if e.mem.u8(flag) != 0 {
        e.mem.set_u32(out + OUT_EXTRA_INFO, end);
        true
    } else {
        false
    }
}
