//! The navmesh maths unit: the XY-plane segment and line intersections and the segment-circle
//! test the path search, the POV search and the smoother call. The 2D cross products are computed
//! as the exe does, one operation at a time at the running thread's precision ([`Real`]), each
//! stored to a float.

use super::layout::Point2;
use super::navmesh::{side, xy};
use super::{copy_point, float, get, real, FAMILY};
use crate::culling::layout::NiPoint3;
use crate::native::{float_precision, to_float, Real};
use engine_core::ptr::{Field, Ptr};
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The 2D point helpers: `004e8880` subtracts (`thiscall`: out, other), `00532fd0` scales
/// (`cdecl`: out, scale, vector), `004dfe30` adds (`thiscall`: out, other). No typed family
/// holds them, so they stay calls by address.
const POINT2_SUBTRACT: u32 = 0x004e_8880;
const POINT2_SCALE: u32 = 0x0053_2fd0;
const POINT2_ADD: u32 = 0x004d_fe30;
/// `004390c0`: whether two points are equal (`thiscall`, one word).
const POINT_EQUALS: u32 = 0x0043_90c0;

/// `FLD p; FMUL q; FCOMP 0.0; TEST AH,0x41; JNZ`: whether the product of two floats is above
/// zero (false for a NaN). As the side tests, the product of two floats is exact in a `double`,
/// so the test takes it there on every thread.
#[inline(always)]
fn product_above_zero(p: f32, q: f32) -> bool {
    f64::from(p) * f64::from(q) > 0.0
}

/// `a / (a - b)`, stored to a float: in `f32` on the main thread, in `f64` on the others
/// ([`Real`]).
#[inline(always)]
fn crossing_fraction(a: f32, b: f32) -> f32 {
    if float_precision() {
        a / (a - b)
    } else {
        to_float(f64::from(a) / (f64::from(a) - f64::from(b)))
    }
}

/// `a / b`, stored to a float, the same way.
#[inline(always)]
fn quotient(a: f32, b: f32) -> f32 {
    if float_precision() {
        a / b
    } else {
        to_float(f64::from(a) / f64::from(b))
    }
}

/// `a + b - c`, stored to a float, in `R` (the exe's order: the sum, then the difference).
#[inline(always)]
fn sum_difference<R: Real>(a: f32, b: f32, c: f32) -> f32 {
    float(real::<R>(a) + real::<R>(b) - real::<R>(c))
}

/// `p.x * q.y - p.y * q.x` (the cross product of two vectors, `FLD p.x; FMUL q.y; FLD p.y; FMUL
/// q.x; FSUBP`), in `R`, stored to a float.
#[inline(always)]
fn cross_vectors<R: Real>(e: &Engine, p: Ptr<NiPoint3>, q: Ptr<NiPoint3>) -> f32 {
    let (p, q) = (xy::<R>(e, p), xy::<R>(e, q));
    float(p[0] * q[1] - p[1] * q[0])
}

/// [`cross_vectors`] at the running thread's precision ([`Real`]).
#[inline(always)]
fn cross_vectors_at(e: &Engine, p: Ptr<NiPoint3>, q: Ptr<NiPoint3>) -> f32 {
    if float_precision() {
        cross_vectors::<f32>(e, p, q)
    } else {
        cross_vectors::<f64>(e, p, q)
    }
}

/// `FLD t; FCOMP 0.0; TEST AH,5; JNP` then `FLD t; FCOMP 1.0; TEST AH,0x41; JNZ`: false when `t`
/// is below 0 or above 1 (ordered); a NaN passes.
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-aware as the exe: an unordered comparison passes.
#[inline(always)]
fn in_unit_range(t: f32) -> bool {
    !(t < 0.0) && !(t > 1.0)
}

/// Copies a 2D point's two floats as words (`MOV`, never through the x87 stack).
#[inline(always)]
fn copy_xy(e: &mut Engine, to: Ptr<Point2>, from: Ptr<Point2>) {
    for f in [Point2::x, Point2::y] {
        let v = e.get(from, f);
        e.set(to, f, v);
    }
}

/// One coordinate of a tangent point's update (`FLD r; FMUL p; FLD q; FMUL h; FSUBP`/`FADDP`,
/// then `FMUL r; FMUL inverse; FADD [target]; FSTP [target]`), in `R`, the target's field
/// incremented.
#[allow(clippy::too_many_arguments)]
#[inline(always)]
fn tangent_axis<R: Real>(
    e: &mut Engine,
    r: f32,
    p: f32,
    q: f32,
    h: f32,
    inverse: f32,
    plus: bool,
    target: Ptr<NiPoint3>,
    field: Field<NiPoint3, f32>,
) {
    let (r, p, q, h, inverse): (R, R, R, R, R) =
        (real(r), real(p), real(q), real(h), real(inverse));
    let left = r * p;
    let right = q * h;
    let combined = if plus { left + right } else { left - right };
    let scaled = (combined * r) * inverse;
    let current: R = get(e, target, field);
    e.set(target, field, float(scaled + current));
}

// Typed from 006ba3d0
/// The 2D point where segment `a`-`b` meets line `c`-`d` (`cdecl(result, a, b, c, d)`), into
/// `result` (two floats): `c + (d - c) * t` with `t` from the cross products, when `a` and `b` are
/// on opposite sides of `c`-`d` (or one on it); otherwise the end point of `a`-`b` nearer that
/// point (`b` when not farther). Returns `result`.
pub fn segment_line_2d(
    e: &mut Engine,
    result: Ptr<Point2>,
    a: Ptr<NiPoint3>,
    b: Ptr<NiPoint3>,
    c: Ptr<NiPoint3>,
    d: Ptr<NiPoint3>,
) -> Ptr<Point2> {
    let side_b = side(e, c, d, b);
    let side_a = side(e, c, d, a);
    let side_c = side(e, a, b, c);
    let sum = if float_precision() {
        sum_difference::<f32>(side_c, side_a, side_b)
    } else {
        sum_difference::<f64>(side_c, side_a, side_b)
    };
    let t = crossing_fraction(side_c, sum);
    e.with_stack(0x44, |e, frame| {
        let direction = frame.byte_add(0x20).cast::<Point2>();
        let scaled_slot = frame.byte_add(0x18).cast::<Point2>();
        let point = frame.byte_add(0x3c).cast::<Point2>();
        e.call(POINT2_SUBTRACT, &args![d, direction, c]);
        e.call(POINT2_SCALE, &args![scaled_slot, t, direction]);
        e.call(POINT2_ADD, &args![c, point, scaled_slot]);
        // FMUL; FCOMP 0.0; TEST AH,0x41; JNZ: the crossing point when the product is not above
        // zero (a NaN goes to the ends).
        if !product_above_zero(side_b, side_a) {
            copy_xy(e, result, point);
            return;
        }
        let to_a = frame.byte_add(0x10).cast::<Point2>();
        let to_b = frame.byte_add(0x8).cast::<Point2>();
        e.call(POINT2_SUBTRACT, &args![point, to_a, a]);
        let distance_a = typed_call!(
            FAMILY,
            0x0059_5c80,
            super::point::length_xy_squared(e, to_a.cast())
        );
        e.call(POINT2_SUBTRACT, &args![point, to_b, b]);
        let distance_b = typed_call!(
            FAMILY,
            0x0059_5c80,
            super::point::length_xy_squared(e, to_b.cast())
        );
        // TEST AH,0x41; JNZ: `b` unless it is farther (ordered).
        if distance_b > distance_a {
            copy_xy(e, result, a.cast());
        } else {
            copy_xy(e, result, b.cast());
        }
    });
    result
}

// Typed from 006ba550
/// The point where segment `a`-`b` meets line `c`-`d` in the XY plane (`cdecl(result, a, b, c,
/// d)`), into `result` (three floats): `a` when `a` equals `b`; else `a + (b - a) * t` from the
/// cross products when `a` and `b` are on opposite sides (or one on it); otherwise the end point
/// nearer that point (`b` when not farther). Returns `result`.
pub fn segment_line(
    e: &mut Engine,
    result: Ptr<NiPoint3>,
    a: Ptr<NiPoint3>,
    b: Ptr<NiPoint3>,
    c: Ptr<NiPoint3>,
    d: Ptr<NiPoint3>,
) -> Ptr<NiPoint3> {
    if e.call(POINT_EQUALS, &args![a, b]).bool() {
        copy_point(e, a, result);
        return result;
    }
    let side_b = side(e, c, d, b);
    let side_a = side(e, c, d, a);
    let t = crossing_fraction(side_a, side_b);
    e.with_stack(0x50, |e, frame| {
        let direction = frame.byte_add(0x2c).cast::<NiPoint3>();
        let scaled_slot = frame.byte_add(0x20).cast::<NiPoint3>();
        let point = frame.byte_add(0x44).cast::<NiPoint3>();
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(e, b, direction, a)
        );
        typed_call!(
            FAMILY,
            0x004a_3760,
            super::point::scaled(e, scaled_slot, t, direction)
        );
        typed_call!(
            FAMILY,
            0x0043_9e90,
            super::point::add(e, a, point, scaled_slot)
        );
        if !product_above_zero(side_b, side_a) {
            copy_point(e, point, result);
            return;
        }
        let to_a = frame.byte_add(0x14).cast::<NiPoint3>();
        let to_b = frame.byte_add(0x8).cast::<NiPoint3>();
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(e, point, to_a, a)
        );
        let distance_a = typed_call!(FAMILY, 0x004a_7290, super::point::length_squared(e, to_a));
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(e, point, to_b, b)
        );
        let distance_b = typed_call!(FAMILY, 0x004a_7290, super::point::length_squared(e, to_b));
        if distance_b > distance_a {
            copy_point(e, a, result);
        } else {
            copy_point(e, b, result);
        }
    });
    result
}

// Typed from 006ba6e0
/// Where segment `c`-`d` meets the line through `a` and `b` in the XY plane (`cdecl(a, b, c, d,
/// out)`): with `ab = b - a`, `cd = d - c` and `ac = c - a`, false when the cross product
/// `ab x cd` is an exact zero (a NaN goes on) or the parameter on `c`-`d`, `(ac x ab) / (ab x cd)`,
/// is outside [0, 1]; otherwise, when `out` is set, `a + ab * ((ac x cd) / (ab x cd))` goes to
/// `out` (three floats) and true is returned.
pub fn line_hit_by_segment(
    e: &mut Engine,
    a: Ptr<NiPoint3>,
    b: Ptr<NiPoint3>,
    c: Ptr<NiPoint3>,
    d: Ptr<NiPoint3>,
    out: Ptr<NiPoint3>,
) -> bool {
    e.with_stack(0x4c, |e, frame| {
        let ab = frame.byte_add(0x28).cast::<NiPoint3>();
        let cd = frame.byte_add(0x38).cast::<NiPoint3>();
        let ac = frame.byte_add(0x1c).cast::<NiPoint3>();
        typed_call!(FAMILY, 0x0043_9ef0, super::point::subtract(e, b, ab, a));
        typed_call!(FAMILY, 0x0043_9ef0, super::point::subtract(e, d, cd, c));
        let denominator = cross_vectors_at(e, ab, cd);
        // FCOMP 0.0; TEST AH,0x44; JP: false only on an ordered zero.
        if denominator == 0.0 {
            return false;
        }
        typed_call!(FAMILY, 0x0043_9ef0, super::point::subtract(e, c, ac, a));
        let along_cd = cross_vectors_at(e, ac, ab);
        let t = quotient(along_cd, denominator);
        if !in_unit_range(t) {
            return false;
        }
        let along_ab = cross_vectors_at(e, ac, cd);
        let s = quotient(along_ab, denominator);
        if !out.is_null() {
            let scaled_slot = frame.byte_add(0xc).cast::<NiPoint3>();
            let sum = frame.cast::<NiPoint3>();
            typed_call!(
                FAMILY,
                0x004a_3760,
                super::point::scaled(e, scaled_slot, s, ab)
            );
            let point = typed_call!(
                FAMILY,
                0x0043_9e90,
                super::point::add(e, a, sum, scaled_slot)
            );
            copy_point(e, point, out);
        }
        true
    })
}

// Typed from 006ba7e0
/// Where segment `a`-`b` meets the line through `c` and `d` in the XY plane (`cdecl(a, b, c, d,
/// out)`): with `cd = d - c`, `ab = b - a` and `ca = a - c`, false when the cross product
/// `cd x ab` is an exact zero (a NaN goes on) or the parameter on `a`-`b`, `(ca x cd) / (cd x ab)`,
/// is outside [0, 1]; otherwise, when `out` is set, `a + ab * t` goes to `out` (three floats) and
/// true is returned.
pub fn segment_hit_by_line(
    e: &mut Engine,
    a: Ptr<NiPoint3>,
    b: Ptr<NiPoint3>,
    c: Ptr<NiPoint3>,
    d: Ptr<NiPoint3>,
    out: Ptr<NiPoint3>,
) -> bool {
    e.with_stack(0x48, |e, frame| {
        let cd = frame.byte_add(0x28).cast::<NiPoint3>();
        let ab = frame.byte_add(0x34).cast::<NiPoint3>();
        let ca = frame.byte_add(0x1c).cast::<NiPoint3>();
        typed_call!(FAMILY, 0x0043_9ef0, super::point::subtract(e, d, cd, c));
        typed_call!(FAMILY, 0x0043_9ef0, super::point::subtract(e, b, ab, a));
        let denominator = cross_vectors_at(e, cd, ab);
        if denominator == 0.0 {
            return false;
        }
        typed_call!(FAMILY, 0x0043_9ef0, super::point::subtract(e, a, ca, c));
        let along = cross_vectors_at(e, ca, cd);
        let t = quotient(along, denominator);
        if !in_unit_range(t) {
            return false;
        }
        if !out.is_null() {
            let scaled_slot = frame.byte_add(0xc).cast::<NiPoint3>();
            let sum = frame.cast::<NiPoint3>();
            typed_call!(
                FAMILY,
                0x004a_3760,
                super::point::scaled(e, scaled_slot, t, ab)
            );
            let point = typed_call!(
                FAMILY,
                0x0043_9e90,
                super::point::add(e, a, sum, scaled_slot)
            );
            copy_point(e, point, out);
        }
        true
    })
}

// Typed from 006ba8c0
/// The two tangent points from `point` to the circle of `radius` around `center` in the XY plane
/// (`cdecl(center, radius, point, first, second)`): false unless `radius * radius <= l` (ordered),
/// `l` the squared 2D length of `v = point - center`; else `h = sqrt(l - r * r)`, both outputs
/// start as `center` (three words) and get
/// `first += ((r*v.x - v.y*h)*r/l, (r*v.y + v.x*h)*r/l)`,
/// `second += ((r*v.x + v.y*h)*r/l, (r*v.y - v.x*h)*r/l)`
/// (each product times `r`, then times `1 / l`, in the exe's order); true.
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-aware as the exe: an unordered comparison takes its branch.
pub fn circle_tangents(
    e: &mut Engine,
    center: Ptr<NiPoint3>,
    radius: f32,
    point: Ptr<NiPoint3>,
    first: Ptr<NiPoint3>,
    second: Ptr<NiPoint3>,
) -> bool {
    // The frame's `v` at +0x14.
    let (v_x, v_y, length) = e.with_stack(0x20, |e, frame| {
        let v = frame.byte_add(0x14).cast::<NiPoint3>();
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(e, point, v, center)
        );
        let length = typed_call!(FAMILY, 0x0059_5c80, super::point::length_xy_squared(e, v));
        (e.get(v, NiPoint3::x), e.get(v, NiPoint3::y), length)
    });
    let r_squared = radius * radius;
    // FLD l; FLD r2; FCOMPP; TEST AH,0x41; JP: on unless r2 is above l (or unordered).
    if !(r_squared <= length) {
        return false;
    }
    // `FLD l; FLD1; FDIVRP` (`DE F1`): 1 / l, stored to a float.
    let inverse = quotient(1.0, length);
    let difference = length - r_squared;
    let h = typed_call!(FAMILY, 0x0040_19b0, super::point::root(e, difference));
    copy_point(e, center, first);
    copy_point(e, center, second);
    let update = |e: &mut Engine, p: f32, q: f32, plus: bool, target: Ptr<NiPoint3>, field| {
        if float_precision() {
            tangent_axis::<f32>(e, radius, p, q, h, inverse, plus, target, field)
        } else {
            tangent_axis::<f64>(e, radius, p, q, h, inverse, plus, target, field)
        }
    };
    update(e, v_x, v_y, false, first, NiPoint3::x);
    update(e, v_y, v_x, true, first, NiPoint3::y);
    update(e, v_x, v_y, true, second, NiPoint3::x);
    update(e, v_y, v_x, false, second, NiPoint3::y);
    true
}

// Typed from 006ba9e0
/// `NavMeshMath::SegmentCircleIntersection` (`cdecl(a, b, center, radius)`): whether segment
/// `a`-`b` comes closer than `radius` to `center`: the closest point is `a` when the projection
/// is not past `a`, `b` when it is at or past `b`, else `a + (b - a) * t`; true when its squared
/// distance is below `radius * radius`.
pub fn segment_circle_intersection(
    e: &mut Engine,
    a: Ptr<NiPoint3>,
    b: Ptr<NiPoint3>,
    center: Ptr<NiPoint3>,
    radius: f32,
) -> bool {
    e.with_stack(0x58, |e, frame| {
        let segment = frame.byte_add(0x34).cast::<NiPoint3>();
        let to_center = frame.byte_add(0x4c).cast::<NiPoint3>();
        let closest = frame.byte_add(0x40).cast::<NiPoint3>();
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(e, b, segment, a)
        );
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(e, center, to_center, a)
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, closest));
        let along = typed_call!(
            leaf::FAMILY,
            0x004b_6190,
            leaf::point3_dot(e, segment, to_center)
        );
        // FCOMP 0.0; TEST AH,0x41; JP: `a` when the projection is not above zero (a NaN goes on).
        if along <= 0.0 {
            copy_point(e, a, closest);
        } else {
            let length = typed_call!(
                leaf::FAMILY,
                0x004b_6190,
                leaf::point3_dot(e, segment, segment)
            );
            // TEST AH,1; JNZ: `b` when the projection is at or past the squared length.
            if along >= length {
                copy_point(e, b, closest);
            } else {
                let t = quotient(along, length);
                let scaled_slot = frame.byte_add(0x20).cast::<NiPoint3>();
                let point = frame.byte_add(0x14).cast::<NiPoint3>();
                typed_call!(
                    FAMILY,
                    0x004a_3760,
                    super::point::scaled(e, scaled_slot, t, segment)
                );
                let p = typed_call!(
                    FAMILY,
                    0x0043_9e90,
                    super::point::add(e, a, point, scaled_slot)
                );
                copy_point(e, p, closest);
            }
        }
        let offset = frame.byte_add(8).cast::<NiPoint3>();
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(e, center, offset, closest)
        );
        let distance = typed_call!(FAMILY, 0x004a_7290, super::point::length_squared(e, offset));
        // FLD radius; FMUL radius; FCOMP squared; TEST AH,0x41: the product above the squared
        // distance, the product unstored: a float on the main thread, exact in a double on the
        // others.
        if float_precision() {
            radius * radius > distance
        } else {
            f64::from(radius) * f64::from(radius) > f64::from(distance)
        }
    })
}
