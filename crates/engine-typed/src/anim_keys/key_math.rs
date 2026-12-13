//! The animation keys' float maths (the `NiAnimation` unit at `00a298f0`): the linear blend of two
//! quaternions, the first derivative of two position keys and the scalar times a quaternion.
//!
//! Native maths at the running thread's precision ([`Real`]): every operation rounded as the exe's
//! x87 code rounds it there, and every float the exe stores rounded to a float.

use super::quaternion;
use super::FAMILY;
use crate::native::Real;
use engine_core::ptr::Ptr;
use engine_core::{typed_call, Engine};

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

/// [`quat_lerp`]'s four words at precision `R`.
fn quat_lerp_words<R: Real>(e: &Engine, time: f32, first: u32, second: u32) -> [u32; 4] {
    let t = R::load(time.to_bits());
    let rest = round(R::ONE - t);
    let mut scaled_first = [R::ZERO; 4];
    for word in 0..4u32 {
        let at = first.wrapping_add(4 + 4 * word);
        // The last component is loaded as a memory operand of the multiply, the others first.
        scaled_first[word as usize] = if word == 3 {
            round(rest * ld::<R>(e, at))
        } else {
            round(ld::<R>(e, at) * rest)
        };
    }
    let mut sums = [R::ZERO; 4];
    for word in 0..4u32 {
        let at = second.wrapping_add(4 + 4 * word);
        let scaled = if word == 3 {
            round(t * ld::<R>(e, at))
        } else {
            round(ld::<R>(e, at) * t)
        };
        sums[word as usize] = round(scaled + scaled_first[word as usize]);
    }
    [
        sums[0].store(),
        sums[1].store(),
        sums[2].store(),
        sums[3].store(),
    ]
}

// Typed from 00a2a200
/// The linear interpolation of two quaternions (a function Ghidra did not create; `cdecl`, (time,
/// first key, second key, result)): `result = first * (1 - time) + second * time`, word by word,
/// each product and sum stored as a `float`.
pub fn quat_lerp(e: &mut Engine, time: f32, first: Ptr, second: Ptr, result: Ptr) {
    let words = if crate::native::float_precision() {
        quat_lerp_words::<f32>(e, time, first.addr(), second.addr())
    } else {
        quat_lerp_words::<f64>(e, time, first.addr(), second.addr())
    };
    for (word, bits) in (0u32..).zip(words) {
        e.mem.set_u32(result.addr() + 4 * word, bits);
    }
}

/// [`position_derivative`]'s three words at precision `R`.
fn position_derivative_words<R: Real>(e: &Engine, first: u32, second: u32) -> [u32; 3] {
    let mut words = [0u32; 3];
    for i in 0..3u32 {
        let at = 4 + 4 * i;
        words[i as usize] =
            round(ld::<R>(e, second.wrapping_add(at)) - ld::<R>(e, first.wrapping_add(at))).store();
    }
    words
}

// Typed from 00a2a890
/// The linear position keys' first derivative (`cdecl`, (time (not read), first key, second key,
/// result)): `second - first` of the positions (+4), each difference stored as a `float`.
pub fn position_derivative(e: &mut Engine, _time: u32, first: Ptr, second: Ptr, result: Ptr) {
    let words = if crate::native::float_precision() {
        position_derivative_words::<f32>(e, first.addr(), second.addr())
    } else {
        position_derivative_words::<f64>(e, first.addr(), second.addr())
    };
    for (i, bits) in (0u32..).zip(words) {
        e.mem.set_u32(result.addr() + 4 * i, bits);
    }
}

/// [`scaled_quaternion`]'s four words at precision `R`.
fn scaled_quaternion_words<R: Real>(e: &Engine, scale: f32, q: u32) -> [u32; 4] {
    let s = R::load(scale.to_bits());
    let z = round(round(ld::<R>(e, q + 0xc) * s));
    let y = round(round(ld::<R>(e, q + 8) * s));
    let x = round(round(ld::<R>(e, q + 4) * s));
    let w = round(round(s * ld::<R>(e, q)));
    [w.store(), x.store(), y.store(), z.store()]
}

// Typed from 00a2bc90
/// The scalar times a quaternion (`cdecl`, (result, scalar, quaternion)): each part of the
/// quaternion times the scalar, stored through a `float` stack word, built at `result` by
/// `00a6db50`. Answers `result`.
pub fn scaled_quaternion(e: &mut Engine, result: Ptr, scalar: f32, quaternion_at: Ptr) -> Ptr {
    let words = if crate::native::float_precision() {
        scaled_quaternion_words::<f32>(e, scalar, quaternion_at.addr())
    } else {
        scaled_quaternion_words::<f64>(e, scalar, quaternion_at.addr())
    };
    let f = f32::from_bits;
    typed_call!(
        FAMILY,
        0x00a6_db50,
        quaternion::from_floats(
            e,
            result.cast(),
            f(words[0]),
            f(words[1]),
            f(words[2]),
            f(words[3])
        )
    );
    result
}
