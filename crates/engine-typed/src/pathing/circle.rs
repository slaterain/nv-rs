//! The circle geometry of the path smoother (the `run_006bab00` unit of `fallout shared/pathfinding`):
//! a segment against a circle (where it crosses the circle's unit circle, in the circle's frame),
//! the two segment helpers that set the frame up, a random point in a triangle, and the test
//! between two circles with its object callback.
//!
//! The chains of x87 operations are written once over [`Real`] and run at the running thread's
//! precision, every store rounded to a float as the exe's `FSTP dword` rounds it. Each operation
//! goes through [`mul`]/[`add`]/[`sub`]/[`div`], which give the x87's NaN choice when two NaNs
//! meet (every NaN here has the same payload, so the tie leaves the positive one), as the locals
//! compare by their bits.

use super::layout::{Arc, Point2, Point2Image, Sphere};
use super::{float, real, FAMILY};
use crate::culling::layout::{NiPoint3, NiPoint3Image};
use crate::image;
use crate::native::{float_precision, to_float, Real};
use engine_core::ptr::{Inline, Ptr};
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

image! {
    /// A segment: its start point at `+0` and its end point at `+0xc`.
    pub struct Segment / SegmentImage: 0x18 {
        0x00 start: Inline<NiPoint3> = NiPoint3Image,
        0x0c end: Inline<NiPoint3> = NiPoint3Image,
    }

    /// One crossing of the segment-circle test, after the kind word: the end flag at `+0`, the
    /// point at `+4` and the parameter along the segment at `+0xc`.
    pub struct Crossing / CrossingImage: 0x10 {
        0x00 flag: u32,
        0x04 point: Inline<Point2> = Point2Image,
        0x0c t: f32,
    }
}

/// `005c5420` (cdecl, ST0): a random float.
const RANDOM_FLOAT: u32 = 0x005c_5420;
/// `006e7d10` (`thiscall(this, other)`): copies the segment's two points, as words.
const SEGMENT_COPY: u32 = 0x006e_7d10;
/// `004941c0` (`thiscall(this, divisor)`): each axis times `1 / divisor`, the inverse stored to a
/// float.
const POINT_DIVIDE: u32 = 0x0049_41c0;

/// The float `0.001`, the crossing test's tolerance.
const EPSILON: f32 = 0.001;

/// `ReturnThis` (`006815c0`) on a word.
#[inline(always)]
fn return_this(e: &mut Engine, p: u32) {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, p));
}

/// A value's bits as a float, when it is a NaN: every NaN these functions handle is an input NaN
/// (the quiet `0x7fc00000`) or the indefinite, whose payloads tie, so the exe's two-NaN rule
/// leaves the positive one.
#[inline(always)]
fn nan_bits<R: Real>(v: R) -> Option<u32> {
    let bits = v.store();
    ((bits & 0x7f80_0000) == 0x7f80_0000 && bits & 0x007f_ffff != 0).then_some(bits)
}

/// `a op b` with the x87's NaN choice when both operands are NaN (a tie here, so the positive one
/// wins, as the exe's rule picks); a single NaN propagates as plain arithmetic already does.
#[inline(always)]
fn with_nan_tie<R: Real>(a: R, b: R, op: impl FnOnce(R, R) -> R) -> R {
    match (nan_bits(a), nan_bits(b)) {
        (Some(x), Some(y)) => R::load(x.min(y)),
        _ => op(a, b),
    }
}

/// `a * b` as the exe's `FMUL`.
#[inline(always)]
fn mul<R: Real>(a: R, b: R) -> R {
    with_nan_tie(a, b, |x, y| x * y)
}

/// `a + b` as the exe's `FADD`.
#[inline(always)]
fn add<R: Real>(a: R, b: R) -> R {
    with_nan_tie(a, b, |x, y| x + y)
}

/// `a - b` as the exe's `FSUB`.
#[inline(always)]
fn sub<R: Real>(a: R, b: R) -> R {
    with_nan_tie(a, b, |x, y| x - y)
}

/// `a / b` as the exe's `FDIV`.
#[inline(always)]
fn div<R: Real>(a: R, b: R) -> R {
    with_nan_tie(a, b, |x, y| x / y)
}

/// `s + t > 1` at the running thread's precision.
#[inline(always)]
fn sum_above_one<R: Real>(s: f32, t: f32) -> bool {
    add(R::load(s.to_bits()), R::load(t.to_bits())) > R::ONE
}

/// The crossing range test: `-eps <= t <= 1 + eps`, the bounds at the thread's precision (a NaN
/// fails both compares, as the exe's flag tests make it).
#[inline(always)]
fn in_range<R: Real>(t: f32, eps: f32) -> bool {
    let (t, eps) = (R::load(t.to_bits()), R::load(eps.to_bits()));
    t >= -eps && t <= add(eps, R::ONE)
}

/// The crossing's end flag: 2 near an end (`t < eps` or `t > 1 - eps`), else 1.
#[inline(always)]
fn end_kind<R: Real>(t: f32, eps: f32) -> u32 {
    let (t, eps) = (R::load(t.to_bits()), R::load(eps.to_bits()));
    if eps > t || t > sub(R::ONE, eps) {
        2
    } else {
        1
    }
}

// Typed from 006bb510
/// Adds `offset` to both points of the segment (`+0` and `+0xc`, each `0063c8a0`); the caller
/// passes the negated circle centre to put the segment in the circle's frame.
pub fn add_offset(e: &mut Engine, this: Ptr<Segment>, offset: Ptr<NiPoint3>) {
    typed_call!(
        FAMILY,
        0x0063_c8a0,
        super::point::add_to(e, this.at(Segment::start), offset)
    );
    typed_call!(
        FAMILY,
        0x0063_c8a0,
        super::point::add_to(e, this.at(Segment::end), offset)
    );
}

// Typed from 006bb540
/// The segment's direction (its end minus its start, `00439ef0`) into `out`; returns `out`.
pub fn direction(e: &mut Engine, this: Ptr<Segment>, out: Ptr<NiPoint3>) -> Ptr<NiPoint3> {
    typed_call!(
        FAMILY,
        0x0043_9ef0,
        super::point::subtract(e, this.at(Segment::end), out, this.at(Segment::start))
    )
}

// Typed from 006bbad0
/// A random point in the triangle `a`, `b`, `c` into `out`: two random floats (`005c5420`) drawn
/// again while their sum is above 1, then `a + (b - a) * s + (c - a) * t` (`0045bb20`,
/// `00439e90`). Returns `out`.
pub fn random_in_triangle(
    e: &mut Engine,
    out: Ptr<NiPoint3>,
    a: Ptr<NiPoint3>,
    b: Ptr<NiPoint3>,
    c: Ptr<NiPoint3>,
) -> Ptr<NiPoint3> {
    e.with_stack(0x44, |e, frame| {
        let l = |x: u32| frame.addr() + 0x44 - x;
        let at = |x: u32| Ptr::<NiPoint3>::new(l(x));
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(e, b, at(0x1c), a)
        );
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(e, c, at(0x10), a)
        );
        let mut s = to_float(e.call(RANDOM_FLOAT, &args![]).f64());
        let mut t = to_float(e.call(RANDOM_FLOAT, &args![]).f64());
        // `TEST AH,0x41; JNZ`: drawn again while the sum is above 1, at the thread's precision.
        loop {
            let above = if float_precision() {
                sum_above_one::<f32>(s, t)
            } else {
                sum_above_one::<f64>(s, t)
            };
            if !above {
                break;
            }
            s = to_float(e.call(RANDOM_FLOAT, &args![]).f64());
            t = to_float(e.call(RANDOM_FLOAT, &args![]).f64());
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(e, at(0x10), at(0x44), t)
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(e, at(0x1c), at(0x2c), s)
        );
        typed_call!(
            FAMILY,
            0x0043_9e90,
            super::point::add(e, a, at(0x38), at(0x2c))
        );
        typed_call!(
            FAMILY,
            0x0043_9e90,
            super::point::add(e, at(0x38), out, at(0x44))
        );
    });
    out
}

// Typed from 006bac20
/// Where the segment crosses the unit circle of `circle` (both put in the circle's frame: its
/// centre negated `004a0bd0` and added by `006bb510`, then divided by its radius at `+0xc`,
/// `004941c0`), solved along `x` when `y` does not move (or `|dx| > |dy|`), else along `y`.
/// `out` gets the kind (0 no crossing, 1/2 one end, 3 a tangent, 4 two crossings, 5 the segment
/// inside) and per crossing (`out+4`, `out+0x14`) its end flag (1, or 2 near an end), the point
/// and its parameter along the segment. False for a radius not above 0.
pub fn segment_circle(
    e: &mut Engine,
    circle: Ptr<Sphere>,
    segment: Ptr<Segment>,
    out: Ptr,
) -> bool {
    if float_precision() {
        crossings::<f32>(e, circle, segment, out)
    } else {
        crossings::<f64>(e, circle, segment, out)
    }
}

/// [`segment_circle`] at the running thread's precision `R`. The stack locals sit where the
/// translation puts them.
fn crossings<R: Real>(
    e: &mut Engine,
    circle: Ptr<Sphere>,
    segment: Ptr<Segment>,
    out: Ptr,
) -> bool {
    e.with_stack(0xf0, |e, frame| {
        let l = |x: u32| frame.addr() + 0xf0 - x;
        // `FSTP dword` at `at`: `v` rounded to a float, stored.
        let put = |e: &mut Engine, at: u32, v: R| e.mem.set_u32(at, float(v).to_bits());
        // `FLD dword` at `at`, as `R`.
        let get = |e: &Engine, at: u32| real::<R>(f32::from_bits(e.mem.u32(at)));
        // The parameter of the crossing at `entry` along the coordinate `coordinate` of the
        // segment: `((1 * entry) - start) * inverse`, stored at `entry + 0xc`.
        let t_of = |e: &mut Engine, entry: u32, coordinate: u32, start: u32, inverse: u32| {
            let value = mul(
                sub(
                    mul(get(e, l(0x8)), get(e, entry + coordinate)),
                    get(e, start),
                ),
                get(e, inverse),
            );
            put(e, entry + 0xc, value);
        };

        let eps = l(0x4);
        e.mem.set_u32(eps, x87_quiet_bits(EPSILON.to_bits()));
        let one_point = l(0x8);
        let one_squared = l(0xc);
        let start = l(0x38);
        let (start_x, start_y) = (l(0x38), l(0x34));
        let (dir_x, dir_y) = (l(0x20), l(0x1c));
        let radius = f32::from_bits(x87_quiet_bits(e.get(circle, Sphere::radius).to_bits()));
        // `FCOMP 0.0`: false for a radius not above 0 (a NaN goes on).
        if get(e, circle.addr() + 0xc) <= R::ZERO {
            return false;
        }
        let first = out.addr() + 4;
        let second = out.addr() + 0x14;
        e.call(SEGMENT_COPY, &args![start, segment]);
        let center = Ptr::<NiPoint3>::new(l(0xdc));
        typed_call!(
            FAMILY,
            0x004a_0bd0,
            super::point::negated(e, circle.cast(), center)
        );
        typed_call!(
            FAMILY,
            0x006b_b510,
            add_offset(e, Ptr::<Segment>::new(start), center)
        );
        e.mem.set_u32(one_point, 1.0f32.to_bits());
        e.call(POINT_DIVIDE, &args![start, radius]);
        e.call(POINT_DIVIDE, &args![l(0x2c), radius]);
        typed_call!(
            FAMILY,
            0x006b_b540,
            direction(e, Ptr::<Segment>::new(start), Ptr::<NiPoint3>::new(l(0x20)))
        );
        put(e, one_squared, mul(get(e, one_point), get(e, one_point)));

        let dx = get(e, dir_x);
        let dy = get(e, dir_y);
        let along_x = if dy == R::ZERO && dx != R::ZERO {
            true
        } else if dy != R::ZERO && dx == R::ZERO {
            false
        } else {
            let fx = typed_call!(
                FAMILY,
                0x0040_8840,
                super::point::abs(e, f32::from_bits(e.mem.u32(dir_x)))
            );
            let fy = typed_call!(
                FAMILY,
                0x0040_8840,
                super::point::abs(e, f32::from_bits(e.mem.u32(dir_y)))
            );
            fy < fx
        };

        if along_x {
            let (inverse, slope, intercept) = (l(0x54), l(0x50), l(0x4c));
            let (k, intercept2, disc) = (l(0x48), l(0x44), l(0x58));
            put(e, inverse, div(R::ONE, get(e, dir_x)));
            put(e, slope, mul(get(e, dir_y), get(e, inverse)));
            put(
                e,
                intercept,
                sub(get(e, start_y), mul(get(e, slope), get(e, start_x))),
            );
            put(e, l(0x40), mul(get(e, slope), get(e, slope)));
            put(e, k, add(get(e, l(0x40)), R::ONE));
            put(e, intercept2, mul(get(e, intercept), get(e, intercept)));
            put(
                e,
                disc,
                mul(
                    sub(mul(get(e, one_squared), get(e, k)), get(e, intercept2)),
                    get(e, one_squared),
                ),
            );
            if get(e, disc) < -get(e, eps) {
                e.mem.set_u32(out.addr(), 0);
                return false;
            }
            if get(e, eps) > get(e, disc) {
                e.mem.set_u32(out.addr(), 3);
                put(e, l(0x5c), div(R::ONE, mul(get(e, one_squared), get(e, k))));
                put(e, l(0x68), mul(get(e, intercept), get(e, one_point)));
                return_this(e, l(0x64));
                let x = mul(mul(get(e, slope), -get(e, l(0x68))), get(e, l(0x5c)));
                put(e, l(0x64), x);
                put(e, l(0x60), mul(get(e, l(0x68)), get(e, l(0x5c))));
                typed_call!(
                    FAMILY,
                    0x0069_85f0,
                    super::pov::copy_pair(
                        e,
                        Ptr::<Point2>::new(first + 4),
                        Ptr::<Point2>::new(l(0x64))
                    )
                );
                t_of(e, first, 4, start_x, inverse);
            } else {
                e.mem.set_u32(out.addr(), 4);
                put(e, l(0x6c), div(R::ONE, mul(get(e, one_squared), get(e, k))));
                let root = typed_call!(
                    FAMILY,
                    0x0040_19b0,
                    super::point::root(e, f32::from_bits(e.mem.u32(disc)))
                );
                put(e, l(0x74), real(root));
                put(e, l(0x70), mul(get(e, intercept), get(e, one_point)));
                let (scale, root, offset) = (l(0x6c), l(0x74), l(0x70));
                let (p1, p2) = (l(0x7c), l(0x84));
                return_this(e, p1);
                let v = add(mul(get(e, slope), -get(e, offset)), get(e, root));
                put(e, p1, mul(v, get(e, scale)));
                let v = add(mul(get(e, slope), get(e, root)), get(e, offset));
                put(e, p1 + 4, mul(v, get(e, scale)));
                return_this(e, p2);
                let v = sub(mul(get(e, slope), -get(e, offset)), get(e, root));
                put(e, p2, mul(v, get(e, scale)));
                let v = sub(get(e, offset), mul(get(e, slope), get(e, root)));
                put(e, p2 + 4, mul(v, get(e, scale)));
                let (a, b) = if get(e, dir_x) < R::ZERO {
                    (p1, p2)
                } else {
                    (p2, p1)
                };
                typed_call!(
                    FAMILY,
                    0x0069_85f0,
                    super::pov::copy_pair(e, Ptr::<Point2>::new(first + 4), Ptr::<Point2>::new(a))
                );
                typed_call!(
                    FAMILY,
                    0x0069_85f0,
                    super::pov::copy_pair(e, Ptr::<Point2>::new(second + 4), Ptr::<Point2>::new(b))
                );
                t_of(e, first, 4, start_x, inverse);
                t_of(e, second, 4, start_x, inverse);
            }
        } else {
            let (inverse, slope, intercept) = (l(0xa0), l(0x9c), l(0x98));
            let (k, intercept2, disc) = (l(0x90), l(0x8c), l(0x94));
            put(e, inverse, div(R::ONE, get(e, dir_y)));
            put(e, slope, mul(get(e, dir_x), get(e, inverse)));
            put(
                e,
                intercept,
                sub(get(e, start_x), mul(get(e, slope), get(e, start_y))),
            );
            put(e, l(0x88), mul(get(e, slope), get(e, slope)));
            put(e, k, add(get(e, l(0x88)), R::ONE));
            put(e, intercept2, mul(get(e, intercept), get(e, intercept)));
            put(
                e,
                disc,
                mul(
                    sub(mul(get(e, one_squared), get(e, k)), get(e, intercept2)),
                    get(e, one_squared),
                ),
            );
            if get(e, disc) < -get(e, eps) {
                e.mem.set_u32(out.addr(), 0);
                return false;
            }
            if get(e, eps) > get(e, disc) {
                e.mem.set_u32(out.addr(), 3);
                put(e, l(0xa4), div(R::ONE, mul(get(e, one_squared), get(e, k))));
                put(e, l(0xb0), mul(get(e, intercept), get(e, one_point)));
                return_this(e, l(0xac));
                put(e, l(0xac), mul(get(e, l(0xb0)), get(e, l(0xa4))));
                let y = mul(mul(get(e, slope), -get(e, l(0xb0))), get(e, l(0xa4)));
                put(e, l(0xa8), y);
                typed_call!(
                    FAMILY,
                    0x0069_85f0,
                    super::pov::copy_pair(
                        e,
                        Ptr::<Point2>::new(first + 4),
                        Ptr::<Point2>::new(l(0xac))
                    )
                );
                t_of(e, first, 8, start_y, inverse);
            } else {
                e.mem.set_u32(out.addr(), 4);
                put(e, l(0xb4), div(R::ONE, mul(get(e, one_squared), get(e, k))));
                let root = typed_call!(
                    FAMILY,
                    0x0040_19b0,
                    super::point::root(e, f32::from_bits(e.mem.u32(disc)))
                );
                put(e, l(0xbc), real(root));
                put(e, l(0xb8), mul(get(e, intercept), get(e, one_point)));
                let (scale, root, offset) = (l(0xb4), l(0xbc), l(0xb8));
                let (p1, p2) = (l(0xc4), l(0xcc));
                return_this(e, p1);
                let v = add(mul(get(e, slope), get(e, root)), get(e, offset));
                put(e, p1, mul(v, get(e, scale)));
                let v = add(mul(get(e, slope), -get(e, offset)), get(e, root));
                put(e, p1 + 4, mul(v, get(e, scale)));
                return_this(e, p2);
                let v = sub(get(e, offset), mul(get(e, slope), get(e, root)));
                put(e, p2, mul(v, get(e, scale)));
                let v = sub(mul(get(e, slope), -get(e, offset)), get(e, root));
                put(e, p2 + 4, mul(v, get(e, scale)));
                let (a, b) = if get(e, dir_y) < R::ZERO {
                    (p1, p2)
                } else {
                    (p2, p1)
                };
                typed_call!(
                    FAMILY,
                    0x0069_85f0,
                    super::pov::copy_pair(e, Ptr::<Point2>::new(first + 4), Ptr::<Point2>::new(a))
                );
                typed_call!(
                    FAMILY,
                    0x0069_85f0,
                    super::pov::copy_pair(e, Ptr::<Point2>::new(second + 4), Ptr::<Point2>::new(b))
                );
                t_of(e, first, 8, start_y, inverse);
                t_of(e, second, 8, start_y, inverse);
            }
        }

        let eps_f = f32::from_bits(e.mem.u32(eps));
        let t_at = |e: &Engine, entry: u32| f32::from_bits(e.mem.u32(entry + 0xc));
        if e.mem.u32(out.addr()) == 3 {
            if in_range::<R>(t_at(e, first), eps_f) {
                let kind = end_kind::<R>(t_at(e, first), eps_f);
                e.mem.set_u32(out.addr() + 4, kind);
                return true;
            }
            e.mem.set_u32(out.addr(), 0);
            return false;
        }
        let first_in = in_range::<R>(t_at(e, first), eps_f);
        let second_in = in_range::<R>(t_at(e, second), eps_f);
        if first_in && second_in {
            e.mem.set_u32(out.addr(), 4);
            let kind = end_kind::<R>(t_at(e, first), eps_f);
            e.mem.set_u32(out.addr() + 4, kind);
            let kind = end_kind::<R>(t_at(e, second), eps_f);
            e.mem.set_u32(out.addr() + 0x14, kind);
            return true;
        }
        if first_in {
            e.mem.set_u32(out.addr(), 2);
            let kind = end_kind::<R>(t_at(e, first), eps_f);
            e.mem.set_u32(out.addr() + 4, kind);
            return true;
        }
        if second_in {
            e.mem.set_u32(out.addr(), 1);
            typed_call!(
                FAMILY,
                0x0069_85f0,
                super::pov::copy_pair(
                    e,
                    Ptr::<Point2>::new(first + 4),
                    Ptr::<Point2>::new(second + 4)
                )
            );
            let t = f32::from_bits(x87_quiet_bits(e.mem.u32(second + 0xc)));
            e.mem.set_u32(first + 0xc, t.to_bits());
            let kind = end_kind::<R>(t_at(e, first), eps_f);
            e.mem.set_u32(out.addr() + 4, kind);
            return true;
        }
        let length = typed_call!(
            FAMILY,
            0x0059_5c80,
            super::point::length_xy_squared(e, Ptr::<NiPoint3>::new(start))
        );
        let kind = if get(e, one_squared) > real::<R>(length) {
            5
        } else {
            0
        };
        e.mem.set_u32(out.addr(), kind);
        false
    })
}

// Typed from 006bb8b0
/// A test between the circles `first` and `second` (centre at `+0`, radius at `+0xc`) and the
/// object `other`: true when either radius is exactly 0, false when the centres coincide in x
/// and y, true when the 2D or the 3D squared distance is above the square of the radius sum or
/// below the square of the radius difference; else the two 2D intersection points of the
/// circles, relative to `first` and divided by its radius, are offered to `other`'s `006a0660`:
/// false as soon as one answers true, else true.
pub fn circle_test(e: &mut Engine, first: Ptr<Sphere>, other: Ptr, second: Ptr<Sphere>) -> bool {
    if float_precision() {
        circles::<f32>(e, first, other, second)
    } else {
        circles::<f64>(e, first, other, second)
    }
}

/// [`circle_test`] at the running thread's precision `R`. The stack locals sit where the
/// translation puts them.
fn circles<R: Real>(e: &mut Engine, first: Ptr<Sphere>, other: Ptr, second: Ptr<Sphere>) -> bool {
    e.with_stack(0x50, |e, frame| {
        let l = |x: u32| frame.addr() + 0x50 - x;
        // `FSTP dword` at `at`: `v` rounded to a float, stored.
        let put = |e: &mut Engine, at: u32, v: R| e.mem.set_u32(at, float(v).to_bits());
        // `FLD dword` at `at`, as `R`.
        let get = |e: &Engine, at: u32| real::<R>(f32::from_bits(e.mem.u32(at)));

        // `TEST AH,0x44; JP`: on unless an ordered zero.
        if get(e, first.addr() + 0xc) == R::ZERO {
            return true;
        }
        if get(e, second.addr() + 0xc) == R::ZERO {
            return true;
        }
        let delta = l(0x48);
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(e, second.cast(), Ptr::<NiPoint3>::new(delta), first.cast())
        );
        let length = typed_call!(
            FAMILY,
            0x004a_7290,
            super::point::length_squared(e, Ptr::<NiPoint3>::new(delta))
        );
        put(e, l(0x4), real(length));
        let flat = typed_call!(
            FAMILY,
            0x0059_5c80,
            super::point::length_xy_squared(e, Ptr::<NiPoint3>::new(delta))
        );
        put(e, l(0x3c), real(flat));
        if get(e, l(0x3c)) == R::ZERO {
            return false;
        }
        put(
            e,
            l(0x8),
            add(get(e, first.addr() + 0xc), get(e, second.addr() + 0xc)),
        );
        // `FCOMPP; TEST AH,0x41; JNZ`: on when the distance is not above the square (NaN included).
        let sum = mul(get(e, l(0x8)), get(e, l(0x8)));
        if get(e, l(0x3c)) > sum {
            return true;
        }
        if get(e, l(0x4)) > sum {
            return true;
        }
        put(
            e,
            l(0x2c),
            sub(get(e, first.addr() + 0xc), get(e, second.addr() + 0xc)),
        );
        // `FCOMPP; TEST AH,0x5; JP`: on when the distance is not below the square (NaN included).
        let difference = mul(get(e, l(0x2c)), get(e, l(0x2c)));
        if get(e, l(0x3c)) < difference {
            return true;
        }
        if get(e, l(0x4)) < difference {
            return true;
        }
        put(
            e,
            l(0x38),
            mul(get(e, first.addr() + 0xc), get(e, first.addr() + 0xc)),
        );
        put(
            e,
            l(0x28),
            mul(get(e, second.addr() + 0xc), get(e, second.addr() + 0xc)),
        );
        let root = typed_call!(
            FAMILY,
            0x0040_19b0,
            super::point::root(e, f32::from_bits(e.mem.u32(l(0x3c))))
        );
        put(e, l(0x30), real(root));
        // `FLD; FLD1; FDIVRP`: 1 / the value.
        put(e, l(0x24), div(R::ONE, get(e, l(0x30))));
        put(e, l(0x20), div(R::ONE, get(e, first.addr() + 0xc)));
        let half = real::<R>(0.5);
        let along = add(get(e, l(0x3c)), sub(get(e, l(0x38)), get(e, l(0x28))));
        put(e, l(0x14), mul(mul(along, half), get(e, l(0x24))));
        put(e, l(0x4c), mul(get(e, l(0x14)), get(e, l(0x14))));
        put(e, l(0x50), sub(get(e, l(0x38)), get(e, l(0x4c))));
        let across = typed_call!(
            FAMILY,
            0x0040_19b0,
            super::point::root(e, f32::from_bits(e.mem.u32(l(0x50))))
        );
        put(e, l(0x34), real(across));
        let (dx, dy) = (l(0x48), l(0x44));
        let (along, across) = (l(0x14), l(0x34));
        let (inverse_radius, inverse_length) = (l(0x20), l(0x24));
        // `(value * 1/r1) * 1/length`, kept in a register.
        let scale =
            |e: &Engine, value: R| mul(mul(value, get(e, inverse_radius)), get(e, inverse_length));

        return_this(e, l(0x1c));
        let x = add(
            mul(get(e, along), get(e, dx)),
            mul(get(e, across), get(e, dy)),
        );
        put(e, l(0x1c), scale(e, x));
        let y = sub(
            mul(get(e, along), get(e, dy)),
            mul(get(e, across), get(e, dx)),
        );
        put(e, l(0x18), scale(e, y));

        return_this(e, l(0x10));
        let x = sub(
            mul(get(e, along), get(e, dx)),
            mul(get(e, across), get(e, dy)),
        );
        put(e, l(0x10), scale(e, x));
        let y = add(
            mul(get(e, along), get(e, dy)),
            mul(get(e, across), get(e, dx)),
        );
        put(e, l(0xc), scale(e, y));

        if typed_call!(
            FAMILY,
            0x006a_0660,
            super::pov::arc_contains(e, other.cast::<Arc>(), Ptr::<Point2>::new(l(0x1c)))
        ) {
            return false;
        }
        if typed_call!(
            FAMILY,
            0x006a_0660,
            super::pov::arc_contains(e, other.cast::<Arc>(), Ptr::<Point2>::new(l(0x10)))
        ) {
            return false;
        }
        true
    })
}
