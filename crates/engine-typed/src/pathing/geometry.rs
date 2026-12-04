//! The unnamed `cdecl` geometry helpers of the engine map: the barycentric coordinates of a point
//! in a 2D triangle, the distance from a point to a line and the closest point on a segment, a
//! segment-plane test, the 2D dot product, and the two 2D segment crossing tests. Points are
//! `NiPoint3`s (three floats) or 2D points (two floats).
//!
//! Floats as [`super`]'s rule: the area, weight and height chains run in [`Real`] at the running
//! thread's precision and store to a float where the exe does; a single operation on two floats
//! (a quotient) is plain `f32` on every thread. A comparison with one of the exe's doubles reads
//! the double from the exe's data, as `FCOM m64` does.

use super::layout::Point2;
use super::navmesh::{cross_2d, product_below_zero, product_not_above_zero, xy};
use super::{copy_point, double_global, float, float_global, get, real, FAMILY};
use crate::culling::layout::NiPoint3;
use crate::dispatch;
use crate::native::{float_precision, to_float, Real};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{typed_call, Engine};
use std::cmp::Ordering;

/// The double `0.0` (`01012060`).
const ZERO: u32 = 0x0101_2060;
/// The double `1.0` (`01012070`).
const ONE: u32 = 0x0101_2070;
/// The float `1e-7` (`0106c288`) the plane test compares the denominator's magnitude with.
const PLANE_EPSILON: u32 = 0x0106_c288;

/// `NiPoint3::Dot` (`004b6190`).
#[inline(always)]
fn dot(e: &mut Engine, a: Ptr<NiPoint3>, b: Ptr<NiPoint3>) -> f32 {
    typed_call!(leaf::FAMILY, 0x004b_6190, leaf::point3_dot(e, a, b))
}

/// `a / b`, with the x87's choice between two NaN operands (a quiet NaN over a signalling one,
/// the larger significand, the positive one on a tie), where plain `f32` division takes the
/// first operand's NaN.
#[inline(always)]
fn div_x87_nan(a: f32, b: f32) -> f32 {
    let q = a / b;
    if !a.is_nan() || !b.is_nan() {
        return q;
    }
    let (x, y) = (a.to_bits(), b.to_bits());
    let quiet = |w: u32| w & 0x0040_0000 != 0;
    let significand = |w: u32| (w | 0x0040_0000) & 0x007f_ffff;
    let chosen = match (quiet(x), quiet(y)) {
        (true, false) => x,
        (false, true) => y,
        _ => match significand(x).cmp(&significand(y)) {
            Ordering::Greater => x,
            Ordering::Less => y,
            Ordering::Equal => x.min(y),
        },
    };
    f32::from_bits(chosen | 0x0040_0000)
}

/// A 2D point's x and y as `R`.
#[inline(always)]
fn xy2<R: Real>(e: &Engine, p: Ptr<Point2>) -> [R; 2] {
    let x: R = get(e, p, Point2::x);
    let y: R = get(e, p, Point2::y);
    [x, y]
}

/// `(a - o) x (b - o)` in x and y of 2D points, in `R` (not stored).
#[inline(always)]
fn cross_2d_raw<R: Real>(e: &Engine, a: Ptr<Point2>, b: Ptr<Point2>, o: Ptr<Point2>) -> R {
    cross_2d::<R>(xy2(e, a), xy2(e, b), xy2(e, o))
}

/// The barycentric weights of `p4` in the 2D triangle `p1`, `p2`, `p3`, in `R`, each stored to a
/// float: `None` when the doubled area `d = (p2 - p1) x (p3 - p1)` is an ordered zero.
#[inline(always)]
fn barycentric_weights<R: Real>(
    e: &Engine,
    p1: Ptr<Point2>,
    p2: Ptr<Point2>,
    p3: Ptr<Point2>,
    p4: Ptr<Point2>,
) -> Option<[f32; 3]> {
    let area = float(cross_2d_raw::<R>(e, p2, p3, p1));
    // FCOMP m64; TEST AH,0x44; JP: none on an ordered zero (a NaN goes on).
    if f64::from(area) == double_global(e, ZERO) {
        return None;
    }
    // `FLD 1.0; FDIV float; FSTP float`.
    let inverse = float(R::ONE / real::<R>(area));
    let mut weights = [0.0f32; 3];
    for (i, (u, v)) in [(p2, p3), (p3, p1), (p1, p2)].into_iter().enumerate() {
        weights[i] = float(cross_2d_raw::<R>(e, u, v, p4) * real::<R>(inverse));
    }
    Some(weights)
}

// Typed from 006b9790
/// Copies the x and y of `p4`, `p3`, `p2` and `p1` (in that order) into local 2D points
/// (`00452dc0`) and returns the barycentric weights of the last in the triangle of the first
/// three (`cdecl(p1, p2, p3, p4, out)`).
pub fn barycentric_copied(
    e: &mut Engine,
    p1: Ptr<NiPoint3>,
    p2: Ptr<NiPoint3>,
    p3: Ptr<NiPoint3>,
    p4: Ptr<NiPoint3>,
    out: Ptr,
) -> bool {
    e.with_stack(0x20, |e, stack| {
        let local = |slot: u32| stack.byte_add(8 * slot).cast::<Point2>();
        for (slot, point) in [(3u32, p4), (2, p3), (1, p2), (0, p1)] {
            let x = e.get(point, NiPoint3::x);
            let y = e.get(point, NiPoint3::y);
            typed_call!(
                dispatch::FAMILY,
                0x0045_2dc0,
                dispatch::math::point2_new(e, local(slot).cast(), x, y)
            );
        }
        typed_call!(
            FAMILY,
            0x006b_9820,
            barycentric_2d(e, local(0), local(1), local(2), local(3), out)
        )
    })
}

// Typed from 006b9820
/// The barycentric coordinates of `p4` in the 2D triangle `p1`, `p2`, `p3` (`cdecl(p1, p2, p3,
/// p4, out)`): `out[0..3]` are `(p2 - p4) x (p3 - p4)`, `(p3 - p4) x (p1 - p4)` and `(p1 - p4) x
/// (p2 - p4)`, each times the float `1 / d` with `d = (p2 - p1) x (p3 - p1)`; false, writing
/// nothing, when `d` is an ordered zero.
pub fn barycentric_2d(
    e: &mut Engine,
    p1: Ptr<Point2>,
    p2: Ptr<Point2>,
    p3: Ptr<Point2>,
    p4: Ptr<Point2>,
    out: Ptr,
) -> bool {
    let weights = if float_precision() {
        barycentric_weights::<f32>(e, p1, p2, p3, p4)
    } else {
        barycentric_weights::<f64>(e, p1, p2, p3, p4)
    };
    let Some(weights) = weights else {
        return false;
    };
    for i in 0..3u32 {
        e.mem
            .set_u32(out.addr() + 4 * i, weights[i as usize].to_bits());
    }
    true
}

// Typed from 006b9940
/// The distance from `point` to the line through `start` and `end` (`cdecl(point, start, end)`):
/// the foot of the perpendicular `start + ratio * (end - start)`, with `ratio` the float quotient
/// of the two dot products, then the root of the squared distance from `point` to it.
pub fn distance_to_line(
    e: &mut Engine,
    point: Ptr<NiPoint3>,
    start: Ptr<NiPoint3>,
    end: Ptr<NiPoint3>,
) -> f32 {
    e.with_stack(0x3c, |e, locals| {
        let slot = |i: u32| locals.byte_add(0xc * i).cast::<NiPoint3>();
        let (direction, offset, projection, foot, difference) =
            (slot(0), slot(1), slot(2), slot(3), slot(4));
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(e, end, direction, start)
        );
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(e, point, offset, start)
        );
        let along = dot(e, offset, direction);
        let squared = dot(e, direction, direction);
        // `FLD along; FDIV float; FSTP ratio`: one operation on two floats.
        let ratio = along / squared;
        let scaled_point = typed_call!(
            FAMILY,
            0x004a_3760,
            super::point::scaled(e, projection, ratio, direction)
        );
        typed_call!(
            FAMILY,
            0x0043_9e90,
            super::point::add(e, start, foot, scaled_point)
        );
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(e, point, difference, foot)
        );
        let distance_squared = dot(e, difference, difference);
        typed_call!(FAMILY, 0x0040_19b0, super::point::root(e, distance_squared))
    })
}

/// The 2D dot product `this.x * other.x + this.y * other.y` in `R`, stored to a float.
#[inline(always)]
fn dot_2d_r<R: Real>(e: &Engine, this: Ptr<Point2>, other: Ptr<Point2>) -> f32 {
    let (x, y): (R, R) = (get(e, this, Point2::x), get(e, this, Point2::y));
    let (ox, oy): (R, R) = (get(e, other, Point2::x), get(e, other, Point2::y));
    float(x * ox + y * oy)
}

// Typed from 006b99e0
/// The 2D dot product `this.x * other.x + this.y * other.y` (`cdecl(this, other)`, `RET 4`): each
/// product and the sum at the thread's precision, stored to a float.
pub fn dot_2d(e: &mut Engine, this: Ptr<Point2>, other: Ptr<Point2>) -> f32 {
    if float_precision() {
        dot_2d_r::<f32>(e, this, other)
    } else {
        dot_2d_r::<f64>(e, this, other)
    }
}

// Typed from 006b9a10
/// Where the segment `start`..`end` crosses the plane through `plane_point` with normal `normal`
/// (`cdecl(start, end, plane_point, normal, out)`): -1 when the segment is parallel (the
/// direction's dot with the normal within `1e-7` in magnitude) and in the plane, 0 when it is
/// parallel off the plane or the crossing falls outside the segment, else 1 with the crossing
/// point at `out`.
pub fn segment_plane(
    e: &mut Engine,
    start: Ptr<NiPoint3>,
    end: Ptr<NiPoint3>,
    plane_point: Ptr<NiPoint3>,
    normal: Ptr<NiPoint3>,
    out: Ptr<NiPoint3>,
) -> i32 {
    let epsilon = float_global(e, PLANE_EPSILON);
    e.with_stack(0x30, |e, locals| {
        let slot = |i: u32| locals.byte_add(0xc * i).cast::<NiPoint3>();
        let (direction, offset, projection, hit) = (slot(0), slot(1), slot(2), slot(3));
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(e, end, direction, start)
        );
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(e, start, offset, plane_point)
        );
        let n1 = dot(e, normal, direction);
        let n2 = -dot(e, normal, offset);
        let magnitude = typed_call!(FAMILY, 0x0040_8840, super::point::abs(e, n1));
        if f64::from(epsilon) > f64::from(magnitude) {
            // FCOMP m64; TEST AH,0x44; JP: -1 on an ordered zero n2 (a NaN gives 0).
            return if f64::from(n2) == double_global(e, ZERO) {
                -1
            } else {
                0
            };
        }
        // `FLD n2; FDIV float; FSTP t`: one operation on two floats, its NaN the x87's choice.
        let t = div_x87_nan(n2, n1);
        // Two FCOMP m64: outside 0.0..1.0 is 0 (a NaN passes the range test).
        if f64::from(t) < double_global(e, ZERO) || f64::from(t) > double_global(e, ONE) {
            return 0;
        }
        let along = typed_call!(
            FAMILY,
            0x004a_3760,
            super::point::scaled(e, projection, t, direction)
        );
        let point = typed_call!(FAMILY, 0x0043_9e90, super::point::add(e, start, hit, along));
        copy_point(e, point, out);
        1
    })
}

// Typed from 006b9c20
/// The point of the segment `start`..`end` closest to `point`, written to `out` and returned
/// (`cdecl(out, point, start, end)`): `start` or `end` when the projection `t = (point - start)
/// . (end - start)` falls outside `0.0..squared length`, else `start + ratio * (end - start)`
/// with `ratio` the float quotient.
pub fn closest_on_segment(
    e: &mut Engine,
    out: Ptr<NiPoint3>,
    point: Ptr<NiPoint3>,
    start: Ptr<NiPoint3>,
    end: Ptr<NiPoint3>,
) -> Ptr<NiPoint3> {
    e.with_stack(0x24, |e, locals| {
        let slot = |i: u32| locals.byte_add(0xc * i).cast::<NiPoint3>();
        let (direction, offset, projection) = (slot(0), slot(1), slot(2));
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(e, end, direction, start)
        );
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(e, point, offset, start)
        );
        let along = dot(e, offset, direction);
        // FCOMP 0.0; TEST AH,1; JP: to `start` when not above zero (a NaN goes on).
        if along <= 0.0 {
            copy_point(e, start, out);
            return out;
        }
        let squared = dot(e, direction, direction);
        if along >= squared {
            copy_point(e, end, out);
            return out;
        }
        // One operation on two floats: plain `f32`.
        let ratio = along / squared;
        let s = typed_call!(
            FAMILY,
            0x004a_3760,
            super::point::scaled(e, projection, ratio, direction)
        );
        typed_call!(FAMILY, 0x0043_9e90, super::point::add(e, start, out, s));
        out
    })
}

/// The two area tests the crossing tests share, in `R`: the float areas `a = (p1 - p4) x (p2 -
/// p4)`, `b = (p1 - p3) x (p2 - p3)` and `c = (p3 - p1) x (p4 - p1)`, and `d = c + b - a`; `Some((c,
/// d))` when `a * b <= 0` and `c * d < 0` (a NaN fails both).
#[inline(always)]
fn crossing_areas<R: Real>(
    e: &Engine,
    p1: Ptr<NiPoint3>,
    p2: Ptr<NiPoint3>,
    p3: Ptr<NiPoint3>,
    p4: Ptr<NiPoint3>,
) -> Option<(f32, f32)> {
    let (a, b, c, d) = (
        xy::<R>(e, p1),
        xy::<R>(e, p2),
        xy::<R>(e, p3),
        xy::<R>(e, p4),
    );
    let first = float(cross_2d::<R>(a, b, d));
    let second = float(cross_2d::<R>(a, b, c));
    // FMUL; FCOMP 0.0; TEST AH,0x41; JP: none when the product is above zero or unordered.
    if !product_not_above_zero(first, second) {
        return None;
    }
    let third = float(cross_2d::<R>(c, d, a));
    // FLD c; FADD b; FSUB a; FSTP d: two operations at the thread's precision, stored.
    let fourth = float(real::<R>(third) + real::<R>(second) - real::<R>(first));
    // FMUL; FCOMP 0.0; TEST AH,5; JP: some when the product is below zero.
    if product_below_zero(third, fourth) {
        Some((third, fourth))
    } else {
        None
    }
}

/// [`crossing_areas`] at the running thread's precision ([`Real`]).
#[inline(always)]
fn areas(
    e: &Engine,
    p1: Ptr<NiPoint3>,
    p2: Ptr<NiPoint3>,
    p3: Ptr<NiPoint3>,
    p4: Ptr<NiPoint3>,
) -> Option<(f32, f32)> {
    if float_precision() {
        crossing_areas::<f32>(e, p1, p2, p3, p4)
    } else {
        crossing_areas::<f64>(e, p1, p2, p3, p4)
    }
}

// Typed from 006ba010
/// Whether the 2D segments `p1`..`p2` and `p3`..`p4` cross (`cdecl(p1, p2, p3, p4)`): with the
/// float areas `a`, `b`, `c` and `d = c + b - a` of [`crossing_areas`], true when `a * b <= 0` and
/// `c * d < 0`.
pub fn segments_cross(
    e: &mut Engine,
    p1: Ptr<NiPoint3>,
    p2: Ptr<NiPoint3>,
    p3: Ptr<NiPoint3>,
    p4: Ptr<NiPoint3>,
) -> bool {
    areas(e, p1, p2, p3, p4).is_some()
}

// Typed from 006ba100
/// [`segments_cross`]'s test, and when the segments cross, the crossing point `p1 + t * (p2 - p1)`
/// with `t = c / (c - d)` (`cdecl(p1, p2, p3, p4, out)`), written to `out` as an `NiPoint3`.
pub fn crossing_at(
    e: &mut Engine,
    p1: Ptr<NiPoint3>,
    p2: Ptr<NiPoint3>,
    p3: Ptr<NiPoint3>,
    p4: Ptr<NiPoint3>,
    out: Ptr<NiPoint3>,
) -> bool {
    let Some((third, fourth)) = areas(e, p1, p2, p3, p4) else {
        return false;
    };
    // `FLD c; FSUB d; FDIVR c; FSTP t`: two operations, at the thread's precision.
    let t = if float_precision() {
        third / (third - fourth)
    } else {
        to_float(f64::from(third) / (f64::from(third) - f64::from(fourth)))
    };
    e.with_stack(0x24, |e, locals| {
        let slot = |i: u32| locals.byte_add(0xc * i).cast::<NiPoint3>();
        let (direction, along, point) = (slot(0), slot(1), slot(2));
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(e, p2, direction, p1)
        );
        let s = typed_call!(
            FAMILY,
            0x004a_3760,
            super::point::scaled(e, along, t, direction)
        );
        let p = typed_call!(FAMILY, 0x0043_9e90, super::point::add(e, p1, point, s));
        copy_point(e, p, out);
    });
    true
}
