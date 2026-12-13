//! The TCB position keys' maths (the `NiAnimation` unit at `00a298f0`): the tangents from tension,
//! continuity and bias, the fill function that computes them and the cubic coefficients, the curve
//! measure, the cubic's first and second derivatives, and the insert function that refills.
//!
//! Native maths at the running thread's precision ([`Real`]): every operation rounded as the exe's
//! x87 code rounds it there, and every float the exe stores rounded to a float.

use super::FAMILY;
use crate::native::Real;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// The doubles 0.5 (`01011588`), 2 (`01011590`), 3 (`01021928`) and 6 (`01034208`).
const HALF_DOUBLE: u32 = 0x0101_1588;
const TWO_DOUBLE: u32 = 0x0101_1590;
const THREE_DOUBLE: u32 = 0x0102_1928;
const SIX_DOUBLE: u32 = 0x0103_4208;
/// The steps `00a2b6d0` takes per key span (an `int`, 20 in the exe's data) and the parameter step
/// (a `float`, set at run time).
const CURVE_STEPS: u32 = 0x011a_7ed4;
const CURVE_STEP: u32 = 0x011f_3658;

/// A float word as `R`.
#[inline(always)]
fn ld<R: Real>(e: &Engine, at: u32) -> R {
    R::load(e.mem.u32(at))
}

/// One step's result rounded to a float (the exe's `FSTP dword` and load back).
#[inline(always)]
fn round<R: Real>(value: R) -> R {
    R::load(value.store())
}

/// The `double` constant at `at` as `R` (exact: it holds a float's value or a small integer).
#[inline(always)]
fn double<R: Real>(e: &Engine, at: u32) -> R {
    R::narrow(f64::from_bits(e.mem.u64(at)))
}

/// Writes three float words to `at`.
fn put3<R: Real>(e: &mut Engine, at: u32, words: [R; 3]) {
    for (i, word) in (0u32..).zip(words) {
        e.mem.set_u32(at + 4 * i, word.store());
    }
}

// Typed from 00a2b1d0
/// [`tangents_typed`] as the exe computes it at the running thread's precision.
pub fn tangents(
    e: &mut Engine,
    this: Ptr,
    previous: Ptr,
    next: Ptr,
    previous_span: f32,
    next_span: f32,
) {
    if crate::native::float_precision() {
        tangents_at::<f32>(e, this, previous, next, previous_span, next_span);
    } else {
        tangents_at::<f64>(e, this, previous, next, previous_span, next_span);
    }
}

/// [`tangents`] at precision `R`.
fn tangents_at<R: Real>(
    e: &mut Engine,
    this: Ptr,
    previous: Ptr,
    next: Ptr,
    previous_span: f32,
    next_span: f32,
) {
    let k = this.addr();
    let p = previous.addr();
    let n = next.addr();
    let d0 = round(ld::<R>(e, k + 4) - ld::<R>(e, p));
    let d1 = round(ld::<R>(e, k + 8) - ld::<R>(e, p + 4));
    let d2 = round(ld::<R>(e, k + 0xc) - ld::<R>(e, p + 8));
    let e0 = round(ld::<R>(e, n) - ld::<R>(e, k + 4));
    let e1 = round(ld::<R>(e, n + 4) - ld::<R>(e, k + 8));
    let e2 = round(ld::<R>(e, n + 8) - ld::<R>(e, k + 0xc));
    let bias_plus = round(ld::<R>(e, k + 0x18) + R::ONE);
    let bias_minus = round(R::ONE - ld::<R>(e, k + 0x18));
    let half = double::<R>(e, HALF_DOUBLE);
    let tension = round((R::ONE - ld::<R>(e, k + 0x10)) * half);
    let continuity_plus = round(ld::<R>(e, k + 0x14) + R::ONE);
    let x = round(continuity_plus * tension);
    let continuity_minus = round(R::ONE - ld::<R>(e, k + 0x14));
    let y = round(tension * continuity_minus);
    let pa = round(x * bias_minus);
    let q0 = round(e0 * pa);
    let q1 = round(e1 * pa);
    let q2 = round(pa * e2);
    let qa = round(y * bias_plus);
    let r0 = round(qa * d0);
    let r1 = round(d1 * qa);
    let r2 = round(qa * d2);
    let sum = |a: R, b: R| round(a + b);
    e.mem.set_u32(k + 0x1c, sum(r0, q0).store());
    e.mem.set_u32(k + 0x20, sum(r1, q1).store());
    e.mem.set_u32(k + 0x24, sum(r2, q2).store());
    let z = round(bias_minus * y);
    let u0 = round(e0 * z);
    let u1 = round(e1 * z);
    let u2 = round(z * e2);
    let w = round(x * bias_plus);
    let v0 = round(d0 * w);
    let v1 = round(d1 * w);
    let v2 = round(d2 * w);
    e.mem.set_u32(k + 0x28, sum(v0, u0).store());
    e.mem.set_u32(k + 0x2c, sum(v1, u1).store());
    e.mem.set_u32(k + 0x30, sum(v2, u2).store());
    let a = R::load(previous_span.to_bits());
    let b = R::load(next_span.to_bits());
    let two = double::<R>(e, TWO_DOUBLE);
    let h = round(two / round(a + b));
    let f1 = round(a * h);
    e.mem
        .set_u32(k + 0x1c, round(ld::<R>(e, k + 0x1c) * f1).store());
    e.mem
        .set_u32(k + 0x20, round(ld::<R>(e, k + 0x20) * f1).store());
    e.mem
        .set_u32(k + 0x24, round(f1 * ld::<R>(e, k + 0x24)).store());
    let f2 = round(h * b);
    e.mem
        .set_u32(k + 0x28, round(ld::<R>(e, k + 0x28) * f2).store());
    e.mem
        .set_u32(k + 0x2c, round(ld::<R>(e, k + 0x2c) * f2).store());
    e.mem
        .set_u32(k + 0x30, round(f2 * ld::<R>(e, k + 0x30)).store());
}

// Typed from 00a2b410
/// The TCB position keys' fill function (`cdecl`, (keys, count, size word, which it does not
/// read)): with two keys or more, each key's tangents (`00a2b1d0`): the first key against the
/// reflection `2 first - second` with spans 1, the middle keys against their neighbours with the
/// time spans, the last against the reflection `2 last - previous` with spans 1. Then for each key
/// but the last, the cubic coefficients from it and the next key: +0x34 `3 (next - key) - (2
/// outgoing + next's incoming)` and +0x40 `(outgoing + next's incoming) - 2 (next - key)`. With no
/// keys the count less one wraps and the second loop runs on (as in the exe; its callers pass
/// keys).
pub fn fill(e: &mut Engine, keys: Ptr, count: u32, _unused_2: u32) {
    if crate::native::float_precision() {
        fill_at::<f32>(e, keys, count);
    } else {
        fill_at::<f64>(e, keys, count);
    }
}

/// [`fill`] at precision `R`.
fn fill_at<R: Real>(e: &mut Engine, keys: Ptr, count: u32) {
    let base = keys.addr();
    let two = double::<R>(e, TWO_DOUBLE);
    let last = count.wrapping_sub(1);
    let one_value = 1.0f32;
    e.with_stack(0x10, |e, local| {
        let local = local.addr();
        if count >= 2 {
            let k0 = base;
            let w0 = round(ld::<R>(e, k0 + 4) * two);
            let w1 = round(ld::<R>(e, k0 + 8) * two);
            let w2 = round(two * ld::<R>(e, k0 + 0xc));
            let k1 = base + 0x4c;
            let z = [
                round(w0 - ld::<R>(e, k1 + 4)),
                round(w1 - ld::<R>(e, k1 + 8)),
                round(w2 - ld::<R>(e, k1 + 0xc)),
            ];
            put3(e, local, z);
            typed_call!(
                FAMILY,
                0x00a2_b1d0,
                tangents(
                    e,
                    Ptr::new(k0),
                    Ptr::new(local),
                    Ptr::new(k1 + 4),
                    one_value,
                    one_value
                )
            );
            if last > 1 {
                let mut value = base + 4;
                for _ in 0..last - 1 {
                    let key = value + 0x48;
                    let span_next = round(ld::<R>(e, value + 0x94) - ld::<R>(e, key));
                    let span_previous = round(ld::<R>(e, key) - ld::<R>(e, value.wrapping_sub(4)));
                    typed_call!(
                        FAMILY,
                        0x00a2_b1d0,
                        tangents(
                            e,
                            Ptr::new(key),
                            Ptr::new(value),
                            Ptr::new(value + 0x98),
                            f32::from_bits(round(span_previous).store()),
                            f32::from_bits(round(span_next).store())
                        )
                    );
                    value += 0x4c;
                }
            }
            let kl = base.wrapping_add(last.wrapping_mul(0x4c));
            let m0 = round(ld::<R>(e, kl + 4) * two);
            let m1 = round(ld::<R>(e, kl + 8) * two);
            let m2 = round(two * ld::<R>(e, kl + 0xc));
            let prior = base
                .wrapping_add(count.wrapping_sub(2).wrapping_mul(0x4c))
                .wrapping_add(4);
            let y = [
                round(m0 - ld::<R>(e, prior)),
                round(m1 - ld::<R>(e, prior + 4)),
                round(m2 - ld::<R>(e, prior + 8)),
            ];
            put3(e, local, y);
            typed_call!(
                FAMILY,
                0x00a2_b1d0,
                tangents(
                    e,
                    Ptr::new(kl),
                    Ptr::new(prior),
                    Ptr::new(local),
                    one_value,
                    one_value
                )
            );
        }
    });
    let two = double::<R>(e, TWO_DOUBLE);
    let three = double::<R>(e, THREE_DOUBLE);
    let mut remaining = last;
    let mut at = base + 0x58;
    while remaining != 0 {
        let a = [
            round(ld::<R>(e, at.wrapping_sub(0x30)) * two),
            round(ld::<R>(e, at.wrapping_sub(0x2c)) * two),
            round(ld::<R>(e, at.wrapping_sub(0x28)) * two),
        ];
        let b = [
            round(a[0] + ld::<R>(e, at.wrapping_add(0x10))),
            round(a[1] + ld::<R>(e, at.wrapping_add(0x14))),
            round(a[2] + ld::<R>(e, at.wrapping_add(0x18))),
        ];
        let c = [
            round(ld::<R>(e, at.wrapping_sub(8)) - ld::<R>(e, at.wrapping_sub(0x54))),
            round(ld::<R>(e, at.wrapping_sub(4)) - ld::<R>(e, at.wrapping_sub(0x50))),
            round(ld::<R>(e, at) - ld::<R>(e, at.wrapping_sub(0x4c))),
        ];
        for i in 0..3u32 {
            let d = round(c[i as usize] * three);
            let value = round(d - b[i as usize]);
            e.mem
                .set_u32(at.wrapping_sub(0x24).wrapping_add(4 * i), value.store());
        }
        let g = [
            round(round(ld::<R>(e, at.wrapping_sub(8)) - ld::<R>(e, at.wrapping_sub(0x54))) * two),
            round(round(ld::<R>(e, at.wrapping_sub(4)) - ld::<R>(e, at.wrapping_sub(0x50))) * two),
            round(round(ld::<R>(e, at) - ld::<R>(e, at.wrapping_sub(0x4c))) * two),
        ];
        let h = [
            round(ld::<R>(e, at.wrapping_sub(0x30)) + ld::<R>(e, at.wrapping_add(0x10))),
            round(ld::<R>(e, at.wrapping_add(0x14)) + ld::<R>(e, at.wrapping_sub(0x2c))),
            round(ld::<R>(e, at.wrapping_add(0x18)) + ld::<R>(e, at.wrapping_sub(0x28))),
        ];
        let b0 = round(h[0] - g[0]);
        e.mem.set_u32(at.wrapping_sub(0x18), b0.store());
        at = at.wrapping_add(0x4c);
        remaining = remaining.wrapping_sub(1);
        let b1 = round(h[1] - g[1]);
        e.mem.set_u32(at.wrapping_sub(0x60), b1.store());
        let b2 = round(h[2] - g[2]);
        e.mem.set_u32(at.wrapping_sub(0x5c), b2.store());
    }
}

// Typed from 00a2b050
/// The TCB position keys' first derivative (`cdecl`, (time, key, next key (not read), result)):
/// `outgoing + t (2 A + 3 t B)`, each step stored as a `float` (the time slot holds `3 t`).
pub fn first_derivative(e: &mut Engine, time: f32, key: Ptr, _unused_2: u32, result: Ptr) {
    if crate::native::float_precision() {
        first_derivative_at::<f32>(e, time, key, result);
    } else {
        first_derivative_at::<f64>(e, time, key, result);
    }
}

/// [`first_derivative`] at precision `R`.
fn first_derivative_at<R: Real>(e: &mut Engine, time: f32, key: Ptr, result: Ptr) {
    let k = key.addr();
    let t = R::load(time.to_bits());
    let t3 = round(double::<R>(e, THREE_DOUBLE) * t);
    let b0 = round(ld::<R>(e, k + 0x40) * t3);
    let b1 = round(ld::<R>(e, k + 0x44) * t3);
    let b2 = round(t3 * ld::<R>(e, k + 0x48));
    let two = double::<R>(e, TWO_DOUBLE);
    let a0 = round(ld::<R>(e, k + 0x34) * two);
    let a1 = round(ld::<R>(e, k + 0x38) * two);
    let a2 = round(two * ld::<R>(e, k + 0x3c));
    let s0 = round(a0 + b0);
    let s1 = round(a1 + b1);
    let s2 = round(a2 + b2);
    let p0 = round(s0 * t);
    let p1 = round(s1 * t);
    let p2 = round(t * s2);
    let r0 = round(ld::<R>(e, k + 0x28) + p0);
    let r1 = round(ld::<R>(e, k + 0x2c) + p1);
    let r2 = round(ld::<R>(e, k + 0x30) + p2);
    let r = result.addr();
    e.mem.set_u32(r, r0.store());
    e.mem.set_u32(r + 4, r1.store());
    e.mem.set_u32(r + 8, r2.store());
}

// Typed from 00a2b130
/// The TCB position keys' second derivative (`cdecl`, (time, key, next key (not read), result)):
/// `2 A + 6 t B`, each step stored as a `float`.
pub fn second_derivative(e: &mut Engine, time: f32, key: Ptr, _unused_2: u32, result: Ptr) {
    if crate::native::float_precision() {
        second_derivative_at::<f32>(e, time, key, result);
    } else {
        second_derivative_at::<f64>(e, time, key, result);
    }
}

/// [`second_derivative`] at precision `R`.
fn second_derivative_at<R: Real>(e: &mut Engine, time: f32, key: Ptr, result: Ptr) {
    let k = key.addr();
    let t6 = round(R::load(time.to_bits()) * double::<R>(e, SIX_DOUBLE));
    let b0 = round(ld::<R>(e, k + 0x40) * t6);
    let b1 = round(ld::<R>(e, k + 0x44) * t6);
    let b2 = round(t6 * ld::<R>(e, k + 0x48));
    let two = double::<R>(e, TWO_DOUBLE);
    let a0 = round(ld::<R>(e, k + 0x34) * two);
    let a1 = round(ld::<R>(e, k + 0x38) * two);
    let a2 = round(two * ld::<R>(e, k + 0x3c));
    let r = result.addr();
    e.mem.set_u32(r, round(a0 + b0).store());
    e.mem.set_u32(r + 4, round(b1 + a1).store());
    e.mem.set_u32(r + 8, round(a2 + b2).store());
}

/// `_CIsqrt` (`00ec6040`): the square root of ST0 (an `f64` argument), in ST0.
const SQRT: u32 = 0x00ec_6040;

// Typed from 00a2b6d0
/// The TCB position keys' curve function (`cdecl`, (keys, count)): the largest `|d1 x d2| / |d1|^2`
/// (the cross product's length from `_CIsqrt`, over the squared length of the first derivative) of
/// every span between neighbouring keys at the parameters `i * step` (`011f3658`) for `i` from 0 to
/// the step count (`011a7ed4`, re-read after each step), starting from 0. With one key it answers
/// 0; with none the count less one wraps and it runs on (as in the exe).
pub fn curve_measure(e: &mut Engine, keys: Ptr, count: u32) -> f32 {
    if crate::native::float_precision() {
        curve_measure_at::<f32>(e, keys, count)
    } else {
        curve_measure_at::<f64>(e, keys, count)
    }
}

/// [`curve_measure`] at precision `R`.
fn curve_measure_at<R: Real>(e: &mut Engine, keys: Ptr, count: u32) -> f32 {
    let mut max = round(R::ZERO);
    let mut remaining = count.wrapping_sub(1);
    if remaining == 0 {
        return f32::from_bits(max.store());
    }
    let mut key = keys.addr();
    let mut steps = e.mem.u32(CURVE_STEPS) as i32;
    e.with_stack(0x18, |e, local| {
        let first = local.addr();
        let second = first + 0xc;
        loop {
            let next = key.wrapping_add(0x4c);
            let mut step = 0i32;
            if steps >= 0 {
                loop {
                    let scale = R::load(e.mem.u32(CURVE_STEP));
                    let u = round(R::narrow(f64::from(step)) * scale);
                    let u = f32::from_bits(engine_core::x87::x87_quiet_bits(u.store()));
                    typed_call!(
                        FAMILY,
                        0x00a2_b050,
                        first_derivative(e, u, Ptr::new(key), next, Ptr::new(first))
                    );
                    typed_call!(
                        FAMILY,
                        0x00a2_b130,
                        second_derivative(e, u, Ptr::new(key), next, Ptr::new(second))
                    );
                    let p0 = ld::<R>(e, first);
                    let p1 = ld::<R>(e, first + 4);
                    let p2 = ld::<R>(e, first + 8);
                    let q0 = ld::<R>(e, second);
                    let q1 = ld::<R>(e, second + 4);
                    let q2 = ld::<R>(e, second + 8);
                    let c0 = round(p1 * q2 - p2 * q1);
                    let c1 = round(p2 * q0 - q2 * p0);
                    let c2 = round(q1 * p0 - q0 * p1);
                    let inner = c0 * c0 + c1 * c1;
                    let cross = round(c2 * c2 + inner);
                    let root = e
                        .call(SQRT, &args![f64::from(f32::from_bits(cross.store()))])
                        .f64();
                    let root = round(R::narrow(root));
                    let length = round(p0 * p0 + p1 * p1 + p2 * p2);
                    let ratio = round(root / length);
                    if max < ratio {
                        max = ratio;
                    }
                    steps = e.mem.u32(CURVE_STEPS) as i32;
                    step += 1;
                    if step > steps {
                        break;
                    }
                }
            }
            remaining = remaining.wrapping_sub(1);
            key = next;
            if remaining == 0 {
                break;
            }
        }
    });
    f32::from_bits(max.store())
}

// Typed from 00a2b850
/// The TCB position keys' insert function (`cdecl`, (time, &keys, &count)): [`super::key_ops::insert_key`],
/// 0x4c-byte keys, the new key's position from `00a276a0` on the old keys with type 3 and its
/// tension, continuity and bias 0; after an insert the keys are filled again (`00a2b410`).
pub fn insert(e: &mut Engine, time: f32, keys_at: Ptr, count_at: Ptr) -> bool {
    if !super::key_ops::insert_key(
        e,
        time,
        keys_at,
        count_at,
        0x4c,
        None,
        24,
        &mut |e, time, old, count, value| {
            e.call(
                super::key_ops::POS_KEY_VALUE,
                &args![value, time, old, 3u32, count, 0x4cu32],
            );
            let zero = 0u32;
            for word in 3..6 {
                e.mem.set_u32(value + 4 * word, zero);
            }
        },
    ) {
        return false;
    }
    let keys = e.mem.u32(keys_at.addr());
    let count = e.mem.u32(count_at.addr());
    typed_call!(FAMILY, 0x00a2_b410, fill(e, Ptr::new(keys), count, 0x4c));
    true
}
