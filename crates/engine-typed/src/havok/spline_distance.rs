//! Sample a spline, refine its nearest parameter, and compare the fit with the data.
use crate::havok::{
    spatial_ops::support_114_vector_copy as vector, spline_basis as basis,
    utility_ops::support_114_vector_set_stores_the_four_components_and_quiets_nans as vectors,
    FAMILY,
};
use engine_core::{
    prelude::*,
    typed_call,
    x87::{x87_add, x87_div, x87_load32, x87_mul, x87_store32, x87_sub},
};
fn wide(v: f32) -> f64 {
    x87_load32(v.to_bits())
}
fn stored(v: f64) -> f32 {
    f32::from_bits(x87_store32(v))
}
fn data(e: &Engine, array: Ptr, index: i32) -> u32 {
    e.mem
        .u32(array.addr())
        .wrapping_add((index as u32).wrapping_mul(4))
}
fn vector_at(e: &Engine, array: Ptr, index: i32) -> Ptr {
    Ptr::new(data(e, array, 4 * index))
}
fn length(e: &mut Engine, v: Ptr) -> f32 {
    typed_call!(
        FAMILY,
        0x00e5_4ae0,
        vector::length_uses_the_crt_square_root(e, v)
    )
}
fn distance(e: &mut Engine, a: Ptr, b: Ptr) -> f32 {
    typed_call!(
        FAMILY,
        0x00e5_4b20,
        vector::distance_of_two_vectors(e, a, b)
    )
}
struct Curve {
    last: i32,
    degree: i32,
    knots: Ptr,
    controls: Ptr,
}
impl Curve {
    fn evaluate(&self, e: &mut Engine, out: Ptr, u: f32) {
        typed_call!(
            FAMILY,
            0x00e5_4630,
            basis::curve_point(e, out, self.last, self.degree, self.knots, self.controls, u)
        );
    }
}
// Typed from 00e54cb0
#[allow(clippy::too_many_arguments)]
#[allow(clippy::neg_cmp_op_on_partial_ord)]
pub fn closest(
    e: &mut Engine,
    last: i32,
    degree: i32,
    knots: Ptr,
    controls: Ptr,
    target: Ptr,
    samples: i32,
    iterations: i32,
    distance_tolerance: f32,
    angle_tolerance: f32,
) -> f32 {
    e.with_stack(0x300, |e, frame| {
        let curve = Curve {
            last,
            degree,
            knots,
            controls,
        };
        let lo = wide(e.mem.f32(data(e, knots, 0)));
        let mut best = e.mem.f32(0x010e_c990);
        let mut u = stored(lo);
        let sample = Ptr::new(frame.addr() + 0x1c0);
        if samples >= 0 {
            let extent = x87_sub(wide(e.mem.f32(data(e, knots, last + degree + 1))), lo);
            for i in 0..=samples {
                let fraction = x87_div(f64::from(i), wide(stored(f64::from(samples))));
                let param = stored(x87_add(x87_mul(fraction, extent), lo));
                curve.evaluate(e, sample, param);
                let d = distance(e, sample, target);
                if d < best {
                    best = d;
                    u = param;
                }
            }
        }
        let delta = Ptr::new(frame.addr() + 0x1d0);
        let tangent = Ptr::new(delta.addr() + 16);
        let curvature = Ptr::new(delta.addr() + 32);
        for _ in 0..iterations {
            for v in [delta, tangent, curvature] {
                typed_call!(
                    FAMILY,
                    0x00e5_3160,
                    vectors::vector_set_stores_the_four_components_and_quiets_nans(
                        e, v, 0.0, 0.0, 0.0, 0.0
                    )
                );
            }
            typed_call!(
                FAMILY,
                0x00e5_44c0,
                basis::curve_derivatives(e, last, degree, knots, controls, u, 2, delta)
            );
            typed_call!(
                FAMILY,
                0x00e5_31d0,
                vector::subtract_components(e, delta, target)
            );
            let close = distance_tolerance >= length(e, delta);
            let angle = typed_call!(FAMILY, 0x00e5_4b50, vector::angle_cosine(e, tangent, delta));
            let aligned = angle_tolerance >= angle;
            if close && aligned {
                break;
            }
            let numerator =
                typed_call!(FAMILY, 0x00e5_35a0, vector::dot_product(e, tangent, delta));
            let bend = typed_call!(
                FAMILY,
                0x00e5_35a0,
                vector::dot_product(e, curvature, delta)
            );
            let speed = typed_call!(FAMILY, 0x00e5_4ad0, vector::squared_length(e, tangent));
            let denom = stored(x87_add(wide(bend), wide(speed)));
            let old = u;
            u = stored(x87_sub(wide(u), x87_div(wide(numerator), wide(denom))));
            let lower = e.mem.f32(data(e, knots, 0));
            let upper = e.mem.f32(data(e, knots, last + degree + 1));
            if !(lower < u) {
                u = lower;
            }
            if !(upper > u) {
                u = upper;
            }
            let norm = length(e, tangent);
            let step = stored(x87_sub(wide(u), wide(old))).abs();
            if close || aligned || wide(distance_tolerance) >= x87_mul(wide(norm), wide(step)) {
                break;
            }
        }
        u
    })
}
// Typed from 00e54fa0
#[allow(clippy::too_many_arguments)]
pub fn distances(
    e: &mut Engine,
    count: i32,
    points: Ptr,
    last: i32,
    degree: i32,
    knots: Ptr,
    controls: Ptr,
    distances: Ptr,
    parameters: Ptr,
    samples: i32,
    iterations: i32,
    distance_tolerance: f32,
    angle_tolerance: f32,
    search: u8,
) {
    e.with_stack(0x300, |e, frame| {
        let curve = Curve {
            last,
            degree,
            knots,
            controls,
        };
        let sample = Ptr::new(frame.addr() + 0x1e0);
        let diff = Ptr::new(frame.addr() + 0x1f0);
        for i in 0..=count {
            let target = vector_at(e, points, i);
            let u = if search != 0 {
                typed_call!(
                    FAMILY,
                    0x00e5_4cb0,
                    closest(
                        e,
                        last,
                        degree,
                        knots,
                        controls,
                        target,
                        samples,
                        iterations,
                        distance_tolerance,
                        angle_tolerance
                    )
                )
            } else {
                e.mem.f32(data(e, parameters, i))
            };
            curve.evaluate(e, sample, u);
            e.mem.set_f32(data(e, parameters, i), u);
            let point = vector_at(e, points, i);
            let v = typed_call!(
                FAMILY,
                0x00e5_32b0,
                vector::vector_difference_into_a_result(e, point, diff, sample)
            );
            let d = length(e, v);
            e.mem.set_f32(data(e, distances, i), d);
        }
    })
}
enum Limits {
    Uniform(Ptr, f32),
    Individual(Ptr, Ptr),
    Search(f32),
}
fn within(e: &mut Engine, out: Ptr, c: Curve, count: i32, points: Ptr, limits: Limits) -> Ptr {
    e.with_stack(0x300, |e, frame| {
        let point = Ptr::new(frame.addr() + 0x1e0);
        let sample = Ptr::new(frame.addr() + 0x1f0);
        let uniform = matches!(limits, Limits::Uniform(..));
        if uniform {
            e.mem.set_u8(out.addr(), 1);
        }
        for i in 0..=count {
            let src = vector_at(e, points, i);
            for offset in [0, 4, 8, 12] {
                e.mem
                    .set_u32(point.addr() + offset, e.mem.u32(src.addr() + offset));
            }
            let u = match limits {
                Limits::Uniform(params, _) | Limits::Individual(params, _) => {
                    e.mem.f32(data(e, params, i))
                }
                Limits::Search(_) => {
                    let eps = e.mem.f32(0x0101_41cc);
                    typed_call!(
                        FAMILY,
                        0x00e5_4cb0,
                        closest(e, c.last, c.degree, c.knots, c.controls, src, 100, 10, eps, eps)
                    )
                }
            };
            c.evaluate(e, sample, u);
            let d = distance(e, point, sample);
            let limit = match limits {
                Limits::Uniform(_, tol) => x87_mul(wide(tol), e.mem.f64(0x0102_90f8)),
                Limits::Individual(_, tols) => {
                    x87_add(wide(e.mem.f32(data(e, tols, i))), e.mem.f64(0x0101_6978))
                }
                Limits::Search(tol) => wide(tol),
            };
            if wide(d) > limit {
                e.mem.set_u8(out.addr(), 0);
                if !uniform {
                    return out;
                }
            }
        }
        if !uniform {
            e.mem.set_u8(out.addr(), 1);
        }
        out
    })
}
// Typed from 00e55080
#[allow(clippy::too_many_arguments)]
pub fn uniform(
    e: &mut Engine,
    out: Ptr,
    last: i32,
    degree: i32,
    controls: Ptr,
    knots: Ptr,
    count: i32,
    points: Ptr,
    parameters: Ptr,
    tolerance: f32,
) -> Ptr {
    within(
        e,
        out,
        Curve {
            last,
            degree,
            controls,
            knots,
        },
        count,
        points,
        Limits::Uniform(parameters, tolerance),
    )
}
// Typed from 00e55140
#[allow(clippy::too_many_arguments)]
pub fn individual(
    e: &mut Engine,
    out: Ptr,
    last: i32,
    degree: i32,
    controls: Ptr,
    knots: Ptr,
    count: i32,
    points: Ptr,
    parameters: Ptr,
    tolerances: Ptr,
) -> Ptr {
    within(
        e,
        out,
        Curve {
            last,
            degree,
            controls,
            knots,
        },
        count,
        points,
        Limits::Individual(parameters, tolerances),
    )
}
// Typed from 00e55200
#[allow(clippy::too_many_arguments)]
pub fn search(
    e: &mut Engine,
    out: Ptr,
    last: i32,
    degree: i32,
    controls: Ptr,
    knots: Ptr,
    count: i32,
    points: Ptr,
    tolerance: f32,
) -> Ptr {
    within(
        e,
        out,
        Curve {
            last,
            degree,
            controls,
            knots,
        },
        count,
        points,
        Limits::Search(tolerance),
    )
}
