//! The compact B-spline interpolators (the Xbox PDB's `NiBSplineData`, `NiBSplineBasisData` and
//! `NiBSplineCompTransformInterpolator` source units): the degree-3 basis of a time
//! (`NiBSplineBasis<float,3>::Compute`), the expansion of compacted 16-bit control points, the value
//! of a compacted curve (`GetCompactedValueDegree3`) and the compact transform interpolator's
//! `Update`, which evaluates its translation, rotation and scale curves. Native maths at the running
//! thread's precision ([`Real`]): each operation rounded as the exe's x87 code rounds it there, each
//! float the exe stores rounded to a float. Every constant the exe reads (0.5, 1/3, 1, 2, 3 and
//! 32767) holds a float's value, so the main thread's `f32` steps are the exe's.
//!
//! Fields as the code reads them (Xbox PDB): `NiBSplineBasis<float,3>`'s control point count (+0),
//! four basis values (+4), last time (+0x14, compared as a word), first and last control point
//! (+0x18, +0x1c), inside `NiBSplineBasisData` at +8; `NiBSplineData`'s compact control points
//! (+0xc, `i16`s); the compact transform interpolator's last time (+8), start and end time (+0xc,
//! +0x10), data (+0x14), basis data (+0x18), transform value (+0x1c: translation, rotation `w x y
//! z` at +0x28, scale +0x38), the three curve handles (+0x3c, +0x40, +0x44; `0xffff` none) and
//! each curve's offset and half range (+0x48, +0x50, +0x58).

use super::FAMILY;
use crate::anim_keys::{self, quaternion};
use crate::crt;
use crate::native::{float_precision, to_float, Real};
use crate::slot_target;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The basis's fields, from the `NiBSplineBasis<float,3>`.
const QUANTITY: u32 = 0;
const VALUES: u32 = 4;
const LAST_TIME: u32 = 0x14;
const MIN: u32 = 0x18;
const MAX: u32 = 0x1c;
/// `NiBSplineData::m_pasCompactControlPoints`.
const COMPACT_POINTS: u32 = 0xc;
/// 0.5 and 1/3 as the exe's floats and doubles hold them (`01016248`, `0106c2e0`, `01011588`,
/// `01099ee0`: the double is the float widened).
const HALF: f32 = 0.5;
const THIRD: f32 = 1.0 / 3.0;
/// The compacted values' scale (`01029790`, the double 32767.0).
const SHORT_SCALE: f32 = 32767.0;

/// `FSTP dword` then `FLD dword`: `value` rounded to a float.
#[inline(always)]
fn rnd<R: Real>(value: R) -> R {
    R::load(value.store())
}

/// `FILD` of `value` then `FSTP dword`: the integer rounded to a float.
#[inline(always)]
fn int<R: Real>(value: i32) -> R {
    R::load(to_float(f64::from(value)).to_bits())
}

/// A word as a signed integer, and back.
#[inline(always)]
fn signed(word: u32) -> i32 {
    i32::from_le_bytes(word.to_le_bytes())
}

#[inline(always)]
fn unsigned(value: i32) -> u32 {
    u32::from_le_bytes(value.to_le_bytes())
}

/// A float constant as `R`.
#[inline(always)]
fn k<R: Real>(value: f32) -> R {
    R::load(value.to_bits())
}

// Typed from 00a62660
/// `NiBSplineBasisData::GetDegree3Basis` (Xbox PDB; `ECX` only): the basis inside the object, at
/// `this + 8`. The exe folds identical code, so this address is the shared `this + 8` getter that
/// about 20 places call (extra data, the shader library, cloning, link fix-ups, control point
/// counts): the same body for all of them, under this family's switch.
pub fn degree3_basis(_e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(this.addr().wrapping_add(8))
}

/// The basis values of the general case (seven control points or more), from the scaled time `u`:
/// the knot distances near the ends and the weights 1, 0.5 and 1/3 chosen by the last control
/// point, each stored as a float, then combined in the exe's order.
fn general<R: Real>(u: R, first: i32, last: i32, span: i32, span_float: R) -> [R; 4] {
    let second_last = span.wrapping_add(1);
    let final_index = second_last.wrapping_add(1);
    let (one, half, third) = (R::ONE, k::<R>(HALF), k::<R>(THIRD));
    let from_five = if last > 5 {
        int(last.wrapping_sub(5))
    } else {
        R::ZERO
    };
    let from_four = if last > 4 {
        int(last.wrapping_sub(4))
    } else {
        R::ZERO
    };
    let from_min = int::<R>(first);
    let from_max_less_two = int::<R>(last.wrapping_sub(2));
    let upper = if last >= second_last {
        span_float
    } else {
        int(last.wrapping_sub(1))
    };
    let upper_end = if last >= span { span_float } else { int(last) };
    let weight_low = if last == 3 { one } else { half };
    let weight_high = if last == final_index { one } else { half };
    let weight_first = match last {
        3 => one,
        4 => half,
        _ => third,
    };
    let weight_middle = if last == 3 || last == final_index {
        half
    } else {
        third
    };
    let weight_last = if last == final_index {
        one
    } else if last == second_last {
        half
    } else {
        third
    };
    let s1 = rnd(u - from_four);
    let s2 = rnd(u - from_min);
    let s3 = rnd(from_max_less_two - u);
    let s4 = rnd(upper - u);
    let s5 = rnd(s3 * weight_low);
    let s6 = rnd(s2 * weight_high);
    let s7 = rnd(s3 * weight_first * s5);
    let s8 = rnd((s5 * s1 + s6 * s4) * weight_middle);
    let s9 = rnd(s6 * (s2 * weight_last));
    let s10 = rnd(u - from_five);
    let s11 = rnd(upper_end - u);
    [s3 * s7, s4 * s8 + s7 * s10, s8 * s1 + s11 * s9, s2 * s9]
}

/// The basis values of six control points, by the last control point (3, 4, or 5 and any other).
fn six<R: Real>(u: R, last: i32) -> [R; 4] {
    let (one, two, three) = (R::ONE, R::ONE + R::ONE, R::ONE + R::ONE + R::ONE);
    let (half, third) = (k::<R>(HALF), k::<R>(THIRD));
    match last {
        3 => {
            let s1 = rnd(one - u);
            let s2 = rnd(two - u);
            let s3 = rnd(u * half);
            let s4 = rnd(s1 * s1);
            let s5 = rnd(half * (s3 * s2 + s1 * u));
            let s6 = rnd(s3 * (u * third));
            let s7 = rnd(three - u);
            [s1 * s4, s4 * u + s2 * s5, s5 * u + s7 * s6, u * s6]
        }
        4 => {
            let s1 = rnd(u - one);
            let s2 = rnd(three - u);
            let s3 = rnd(u * half);
            let s4 = rnd(one - s3);
            let s5 = rnd(half * s1);
            let s6 = rnd(s4 * s4);
            let s7 = rnd((s4 * u + s5 * s2) * third);
            let s8 = rnd(s5 * s5);
            let s9 = rnd(two - u);
            [s9 * s6, s6 * u + s7 * s2, u * s7 + s2 * s8, s8 * s1]
        }
        _ => {
            let s1 = rnd(u - one);
            let s2 = rnd(u - two);
            let s3 = rnd(three - u);
            let s4 = rnd(s3 * half);
            let s5 = rnd(s2 * s2);
            let s6 = rnd(s3 * third * s4);
            let s7 = rnd(half * (s4 * s1 + s3 * s2));
            [s6 * s3, u * s6 + s7 * s3, s1 * s7 + s3 * s5, s5 * s2]
        }
    }
}

/// The basis values of five control points, by the last control point (3, or 4 and any other).
fn five<R: Real>(u: R, last: i32) -> [R; 4] {
    let (one, two, half) = (R::ONE, R::ONE + R::ONE, k::<R>(HALF));
    if last == 3 {
        let s1 = rnd(one - u);
        let s2 = rnd(two - u);
        let s3 = rnd(u * half);
        let s4 = rnd(s1 * s1);
        let s5 = rnd(half * (s3 * s2 + s1 * u));
        let s6 = rnd(s3 * s3);
        [s1 * s4, s4 * u + s5 * s2, s5 * u + s2 * s6, u * s6]
    } else {
        let s1 = rnd(u - one);
        let s2 = rnd(two - u);
        let s3 = rnd(u * half);
        let s4 = rnd(s1 * s1);
        let s5 = rnd(one - s3);
        let s6 = rnd(s5 * s5);
        let s7 = rnd((s3 + s1) * s5);
        [s6 * s2, s6 * u + s7 * s2, u * s7 + s2 * s4, s4 * s1]
    }
}

/// The basis values of four control points.
fn four<R: Real>(u: R) -> [R; 4] {
    let three = R::ONE + R::ONE + R::ONE;
    let s1 = rnd(R::ONE - u);
    let s2 = rnd(u * u);
    let s3 = rnd(s1 * s1);
    [s3 * s1, s3 * (u * three), s1 * (three * s2), u * s2]
}

/// [`basis_compute`] at precision `R` on the basis at `basis`: its first and last control point.
fn compute<R: Real>(e: &mut Engine, basis: u32, time: f32) -> (i32, i32) {
    let field = |offset: u32| basis.wrapping_add(offset);
    let time_bits = time.to_bits();
    if time_bits == e.mem.u32(field(LAST_TIME)) {
        let (first, last) = (e.mem.u32(field(MIN)), e.mem.u32(field(MAX)));
        return (signed(first), signed(last));
    }
    let quantity = signed(e.mem.u32(field(QUANTITY)));
    e.mem.set_u32(field(LAST_TIME), time_bits);
    let t = R::load(time_bits);
    let span = quantity.wrapping_sub(3);
    // FCOM of the time with 1.0: below 1 (ordered) takes the truncated product.
    let last = if time < 1.0 {
        let product = R::narrow(f64::from(span) * t.wide());
        let whole = typed_call!(
            crt::FAMILY,
            0x00ec_62c0,
            crt::math::ftol2_sse(e, product.wide())
        );
        signed(crt::low_word(whole)).wrapping_add(3)
    } else {
        quantity.wrapping_sub(1)
    };
    let first = last.wrapping_sub(3);
    e.mem.set_u32(field(MIN), unsigned(first));
    let span_float = int::<R>(span);
    let u = rnd(t * span_float);
    e.mem.set_u32(field(MAX), unsigned(last));
    // The exe reads the count again to choose the formula.
    let values = match signed(e.mem.u32(field(QUANTITY))) {
        n if n >= 7 => Some(general(u, first, last, span, span_float)),
        6 => Some(six(u, last)),
        5 => Some(five(u, last)),
        4 => Some(four(u)),
        _ => None,
    };
    if let Some(values) = values {
        for (i, value) in (0u32..).zip(values) {
            e.mem.set_u32(field(VALUES + 4 * i), value.store());
        }
    }
    (first, last)
}

// Typed from 00a51e80
/// `NiBSplineBasis<float,3>::Compute` (Xbox PDB; `thiscall(this, time, &first, &last)`, `RET 0xc`):
/// when `time` has the bit pattern of the last time computed, only the stored range is given.
/// Otherwise the time is kept, the last control point is `_ftol2((count - 3) * time) + 3` for a time
/// below 1 (`count - 1` otherwise, NaN included), the first three less, both stored and given, and
/// the four basis values of the scaled time `(count - 3) * time` (a float) are computed: the general
/// uniform-knot formula for seven control points or more, the cases of six, five and four, nothing
/// for fewer.
pub fn basis_compute(e: &mut Engine, this: Ptr, time: f32, first_out: Ptr, last_out: Ptr) {
    let basis = this.addr();
    let (first, last) = if float_precision() {
        compute::<f32>(e, basis, time)
    } else {
        compute::<f64>(e, basis, time)
    };
    e.mem.set_u32(first_out.addr(), unsigned(first));
    e.mem.set_u32(last_out.addr(), unsigned(last));
}

/// One compacted value expanded: `value / 32767 * range + offset` at precision `R`, as a float.
#[inline(always)]
fn expanded<R: Real>(value: i16, offset: R, range: R) -> R {
    let quotient = R::narrow(f64::from(value)) / k::<R>(SHORT_SCALE);
    rnd(quotient * range + offset)
}

/// [`expand_compact`] at precision `R`.
fn expand<R: Real>(e: &mut Engine, source: u32, offset: f32, range: f32, dest: u32, count: u32) {
    let (offset, range) = (R::load(offset.to_bits()), R::load(range.to_bits()));
    for i in 0..count {
        let value = e.mem.i16(source.wrapping_add(2 * i));
        let word = expanded(value, offset, range).store();
        e.mem.set_u32(dest.wrapping_add(4 * i), word);
    }
}

// Typed from 00a89650
/// The expansion of `count` compacted 16-bit values (no Xbox PDB name; `cdecl(source, count,
/// offset, range, dest, count)`, its one caller `GetCompactedValueDegree3`; the second word is not
/// read): each signed value `v` becomes the float `v / 32767.0 * range + offset`.
pub fn expand_compact(
    e: &mut Engine,
    source: Ptr,
    _unused: u32,
    offset: f32,
    range: f32,
    dest: Ptr,
    count: u32,
) {
    let (source, dest) = (source.addr(), dest.addr());
    if float_precision() {
        expand::<f32>(e, source, offset, range, dest, count);
    } else {
        expand::<f64>(e, source, offset, range, dest, count);
    }
}

/// The basis's range at `time` (moved through the x87): `Compute` called as the exe calls it, its
/// first and last control point written into the caller's two stack words (`frame` bytes of locals,
/// the first holding `first_word` and, when given, the second `last_word` before the call), then read.
fn range_of(
    e: &mut Engine,
    basis: u32,
    time: f32,
    frame: u32,
    (first_word, last_word): (u32, Option<u32>),
) -> (i32, i32) {
    e.with_stack(frame, |e, locals| {
        let (first, last) = (locals.addr(), locals.addr().wrapping_add(4));
        e.mem.set_u32(first, first_word);
        if let Some(word) = last_word {
            e.mem.set_u32(last, word);
        }
        let (basis, first_out, last_out) = (Ptr::new(basis), Ptr::new(first), Ptr::new(last));
        let time = f32::from_bits(x87_quiet_bits(time.to_bits()));
        typed_call!(
            FAMILY,
            0x00a5_1e80,
            basis_compute(e, basis, time, first_out, last_out)
        );
        (signed(e.mem.u32(first)), signed(e.mem.u32(last)))
    })
}

/// A compacted curve's value at precision `R` (see [`compacted_value_degree3`]), its `dimension`
/// floats written at `out`. Each control value is expanded where it is used, as the exe's buffer
/// holds it.
#[allow(clippy::too_many_arguments)]
fn compacted<R: Real>(
    e: &mut Engine,
    data: u32,
    time: f32,
    out: u32,
    dimension: u32,
    basis_data: u32,
    handle: u32,
    offset: f32,
    range: f32,
) {
    let basis = basis_data.wrapping_add(8);
    let (first, last) = range_of(e, basis, time, 0x48, (basis_data, None));
    let compact = e.mem.u32(data.wrapping_add(COMPACT_POINTS));
    let index = unsigned(first).wrapping_mul(dimension).wrapping_add(handle);
    let source = compact.wrapping_add(index.wrapping_mul(2));
    let (offset, range) = (R::load(offset.to_bits()), R::load(range.to_bits()));
    let point = |e: &Engine, k: u32| {
        let value = e.mem.i16(source.wrapping_add(2 * k));
        expanded(value, offset, range)
    };
    combine(e, basis, (first, last), out, dimension, point);
}

/// The curve's `dimension` floats at `out` from the basis at `basis` (its range `first..=last`) and
/// the control values `point(k)` in order: the first basis value times the first point, then each
/// further basis value times the next point added on, each step stored as a float.
fn combine<R: Real>(
    e: &mut Engine,
    basis: u32,
    (first, last): (i32, i32),
    out: u32,
    dimension: u32,
    point: impl Fn(&Engine, u32) -> R,
) {
    let weight = |e: &Engine, j: u32| R::load(e.mem.u32(basis.wrapping_add(VALUES + 4 * j)));
    let w0 = weight(e, 0);
    for item in 0..dimension {
        let value = rnd(point(e, item) * w0);
        e.mem.set_u32(out.wrapping_add(4 * item), value.store());
    }
    let next = first.wrapping_add(1);
    if next > last {
        return;
    }
    let steps = unsigned(last).wrapping_sub(unsigned(next));
    let mut k = dimension;
    for step in 0..=steps {
        let w = weight(e, step.wrapping_add(1));
        for item in 0..dimension {
            let at = out.wrapping_add(4 * item);
            let sum = point(e, k) * w + R::load(e.mem.u32(at));
            e.mem.set_u32(at, sum.store());
            k = k.wrapping_add(1);
        }
    }
}

// Typed from 00a526b0
/// `NiBSplineData::GetCompactedValueDegree3` (Xbox PDB; `thiscall(this, time, out, dimension,
/// basis data, handle, offset, half range)`, `RET 0x1c`): the basis data's degree-3 basis at `time`
/// (`GetDegree3Basis` and `Compute`, in place), the four control points from the compact array (at
/// `compact + 2 * (first * dimension + handle)`, each value expanded with the offset and half range
/// as `00a89650` does, in place), and `dimension` floats: the first basis value times the first
/// point, then each further basis value times the next point added on, each step stored.
#[allow(clippy::too_many_arguments)]
pub fn compacted_value_degree3(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    out: Ptr,
    dimension: u32,
    basis_data: Ptr,
    handle: u32,
    offset: f32,
    half_range: f32,
) {
    let (data, out, basis_data) = (this.addr(), out.addr(), basis_data.addr());
    if float_precision() {
        compacted::<f32>(
            e, data, time, out, dimension, basis_data, handle, offset, half_range,
        );
    } else {
        compacted::<f64>(
            e, data, time, out, dimension, basis_data, handle, offset, half_range,
        );
    }
}

/// The compact transform interpolator's fields.
const INTERP_LAST_TIME: u32 = 8;
const START_TIME: u32 = 0xc;
const END_TIME: u32 = 0x10;
const SPLINE_DATA: u32 = 0x14;
const BASIS_DATA: u32 = 0x18;
const TRANSFORM: u32 = 0x1c;
const TRANSLATE: u32 = 0x1c;
const ROTATE: u32 = 0x28;
const ROTATE_X: u32 = 0x2c;
const SCALE: u32 = 0x38;
/// A curve handle with no curve.
const NO_CURVE: u32 = 0xffff;

/// Whether the scale, the rotation's `X` or the translation's first float is set (not `-FLT_MAX`;
/// a NaN is set).
fn transform_is_set(e: &Engine, this: u32) -> bool {
    let set = |offset: u32| f32::from_bits(e.mem.u32(this.wrapping_add(offset))) != f32::MIN;
    set(SCALE) || set(ROTATE_X) || set(TRANSLATE)
}

/// The transform value's eight words copied to `out` (`REP MOVSD`).
fn copy_transform(e: &mut Engine, this: u32, out: u32) {
    for i in 0..8u32 {
        let word = e.mem.u32(this.wrapping_add(TRANSFORM + 4 * i));
        e.mem.set_u32(out.wrapping_add(4 * i), word);
    }
}

/// The curves at the normalized time `time` (a float's bits): each part with a curve evaluated
/// (`GetCompactedValueDegree3` into a local of four floats, with the part's offset and half range
/// moved through the x87) and copied into its field (translation 3 floats, rotation 4, scale 1),
/// the rotation normalized.
fn comp_parts(e: &mut Engine, this: u32, time: u32) {
    let parts = [
        (0x3c, 3u32, 0x48, TRANSLATE),
        (0x40, 4, 0x50, ROTATE),
        (0x44, 1, 0x58, SCALE),
    ];
    e.with_stack(0x10, |e, values| {
        for (handle_at, dimension, scalars, field) in parts {
            let handle = e.mem.u32(this.wrapping_add(handle_at));
            if handle == NO_CURVE {
                continue;
            }
            let range = f32::from_bits(x87_quiet_bits(e.mem.u32(this.wrapping_add(scalars + 4))));
            let offset = f32::from_bits(x87_quiet_bits(e.mem.u32(this.wrapping_add(scalars))));
            let data = Ptr::new(e.mem.u32(this.wrapping_add(SPLINE_DATA)));
            let basis_data = Ptr::new(e.mem.u32(this.wrapping_add(BASIS_DATA)));
            let t = f32::from_bits(time);
            typed_call!(
                FAMILY,
                0x00a5_26b0,
                compacted_value_degree3(
                    e, data, t, values, dimension, basis_data, handle, offset, range
                )
            );
            let out = this.wrapping_add(field);
            for i in 0..dimension {
                let word = e.mem.u32(values.addr().wrapping_add(4 * i));
                e.mem.set_u32(out.wrapping_add(4 * i), word);
            }
            if dimension == 4 {
                typed_call!(
                    anim_keys::FAMILY,
                    0x00a4_ff00,
                    quaternion::fast_normalize(e, Ptr::new(out))
                );
            }
        }
    });
}

// Typed from 00a50f60
/// `NiBSplineCompTransformInterpolator::Update` (Xbox PDB; `thiscall(this, time, target, &out)`,
/// `RET 0xc`; the target is not read): at the last time the transform value is copied out and the
/// answer is whether a part is set. Otherwise the time is normalized to `(time - start) / (end -
/// start)` (a float, at the running thread's precision) and each part with a curve is evaluated
/// ([`compacted_value_degree3`]: translation of dimension 3, rotation 4 then `FastNormalize`, scale
/// 1); the value is copied out, and when a part is set the time is kept (moved through the x87) and
/// the answer is true, else false.
pub fn comp_transform_update(e: &mut Engine, this: Ptr, time: f32, _target: u32, out: Ptr) -> bool {
    let t = this.addr();
    if time == f32::from_bits(e.mem.u32(t.wrapping_add(INTERP_LAST_TIME))) {
        copy_transform(e, t, out.addr());
        return transform_is_set(e, t);
    }
    let normalized = if float_precision() {
        normalized::<f32>(e, t, time)
    } else {
        normalized::<f64>(e, t, time)
    };
    comp_parts(e, t, normalized);
    copy_transform(e, t, out.addr());
    if !transform_is_set(e, t) {
        return false;
    }
    let kept = x87_quiet_bits(time.to_bits());
    e.mem.set_u32(t.wrapping_add(INTERP_LAST_TIME), kept);
    true
}

/// `(time - start) / (end - start)` at precision `R`, as a float's bits.
fn normalized<R: Real>(e: &Engine, this: u32, time: f32) -> u32 {
    let start = R::load(e.mem.u32(this.wrapping_add(START_TIME)));
    let end = R::load(e.mem.u32(this.wrapping_add(END_TIME)));
    ((R::load(time.to_bits()) - start) / (end - start)).store()
}

/// An interpolator's transform `Update` (slot +0x8c, `(time, target, &transform)`): the compact
/// B-spline, the path and the accumulation blend interpolators' directly when the slot holds one,
/// any other through the vtable (the transform and blend interpolators' are kNVSE's,
/// `overridable.tsv`, so they stay virtual).
pub(crate) fn transform_slot(
    e: &mut Engine,
    interpolator: u32,
    time: u32,
    target: u32,
    transform: u32,
) -> bool {
    let (this, out) = (Ptr::new(interpolator), Ptr::new(transform));
    let slot = slot_target(e, interpolator, SLOT_TRANSFORM_UPDATE);
    if slot == 0x00a5_0f60 {
        typed_call!(
            FAMILY,
            0x00a5_0f60,
            comp_transform_update(e, this, f32::from_bits(time), target, out)
        )
    } else if slot == 0x00a3_f120 {
        typed_call!(
            FAMILY,
            0x00a3_f120,
            super::path::update(e, this, f32::from_bits(time), target, out)
        )
    } else if slot == 0x00a3_a580 {
        typed_call!(
            FAMILY,
            0x00a3_a580,
            super::accum::update(e, this, f32::from_bits(time), Ptr::new(target), out)
        )
    } else {
        e.vcall(
            interpolator,
            SLOT_TRANSFORM_UPDATE,
            &args![time, target, transform],
        )
        .bool()
    }
}

/// An interpolator's transform `Update` slot.
const SLOT_TRANSFORM_UPDATE: u32 = 0x8c;

/// `NiBSplineData::m_pafControlPoints`.
const CONTROL_POINTS: u32 = 8;

/// [`value_degree3`] at precision `R`.
fn plain<R: Real>(e: &mut Engine, data: u32, time: f32, out: u32, words: [u32; 3]) {
    let [dimension, basis_data, handle] = words;
    let basis = basis_data.wrapping_add(8);
    let (first, last) = range_of(e, basis, time, 8, (time.to_bits(), Some(data)));
    let points = e.mem.u32(data.wrapping_add(CONTROL_POINTS));
    let index = unsigned(first).wrapping_mul(dimension).wrapping_add(handle);
    let source = points.wrapping_add(index.wrapping_mul(4));
    let point = |e: &Engine, k: u32| R::load(e.mem.u32(source.wrapping_add(4 * k)));
    combine(e, basis, (first, last), out, dimension, point);
}

// Typed from 00a52550
/// `NiBSplineData::GetValueDegree3` (Xbox PDB; `thiscall(this, time, out, dimension, basis data,
/// handle)`, `RET 0x14`): as [`compacted_value_degree3`] with the float control points (at `points +
/// 4 * (first * dimension + handle)`) in place of the compact ones.
pub fn value_degree3(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    out: Ptr,
    dimension: u32,
    basis_data: Ptr,
    handle: u32,
) {
    let words = [dimension, basis_data.addr(), handle];
    if float_precision() {
        plain::<f32>(e, this.addr(), time, out.addr(), words);
    } else {
        plain::<f64>(e, this.addr(), time, out.addr(), words);
    }
}
