//! The path interpolator's arc length (the Xbox PDB's `NiPathInterpolator` source unit): the speed
//! along a path segment (the length of the position keys' first derivative) and the length of a
//! segment up to a ratio (five-point Gauss-Legendre quadrature of the speed), which the constant
//! speed search and the total length run many times a frame for each moving path. Native maths at
//! the running thread's precision ([`Real`]).
//!
//! Fields as the code reads them (Xbox PDB): the interpolator's path data (+0x18, an `NiPosData`:
//! keys +0xc, key type +0x10, key size byte +0x14).

use super::FAMILY;
use crate::anim_keys::{pos_keys, runs_in_place};
use crate::crt;
use crate::native::{float_precision, to_float, Real};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The interpolator's path data and the key data's fields.
const PATH_DATA: u32 = 0x18;
const DATA_KEYS: u32 = 0xc;
const DATA_TYPE: u32 = 0x10;
const DATA_SIZE: u32 = 0x14;
/// The position keys' first derivatives, one function per key type (`011f3c18`; `cdecl`, (ratio,
/// key, next key, &vector)), and the Bezier keys' (the animation keys family's).
const DERIVATIVES: u32 = 0x011f_3c18;
const BEZIER_SLOPE: u32 = 0x00a2_7d60;
/// The quadrature's five abscissas (`011a854c`) and weights (`011a8538`): read where they are.
const ABSCISSAS: u32 = 0x011a_854c;
const WEIGHTS: u32 = 0x011a_8538;

/// The path data's key type, key size and keys (zeros without path data).
fn path_keys(e: &Engine, this: u32) -> (u32, u32, u32) {
    let data = e.mem.u32(this.wrapping_add(PATH_DATA));
    if data == 0 {
        return (0, 0, 0);
    }
    (
        e.mem.u32(data.wrapping_add(DATA_TYPE)),
        u32::from(e.mem.u8(data.wrapping_add(DATA_SIZE))),
        e.mem.u32(data.wrapping_add(DATA_KEYS)),
    )
}

/// [`speed`] at precision `R`.
fn speed_in<R: Real>(e: &mut Engine, this: u32, first: u32, second: u32, ratio: f32) -> f32 {
    let (key_type, size, keys) = path_keys(e, this);
    let key = size.wrapping_mul(first).wrapping_add(keys);
    let next = size.wrapping_mul(second).wrapping_add(keys);
    let function = e
        .mem
        .u32(DERIVATIVES.wrapping_add(key_type.wrapping_mul(4)));
    let t = x87_quiet_bits(ratio.to_bits());
    let [x, y, z] = e.with_stack(12, |e, vector| {
        let words = args![t, key, next, vector];
        if function == BEZIER_SLOPE && runs_in_place(e, BEZIER_SLOPE, &words) {
            let slope = pos_keys::slope::<R>(e, f32::from_bits(t), key);
            for (i, word) in (0u32..).zip(slope) {
                e.mem.set_u32(vector.addr().wrapping_add(4 * i), word);
            }
        } else {
            e.call(function, &words);
        }
        [0u32, 4, 8].map(|offset| R::load(e.mem.u32(vector.addr().wrapping_add(offset))))
    });
    let squared = R::load((y * y + x * x + z * z).store());
    let root = typed_call!(
        crt::FAMILY,
        0x00ec_6040,
        crt::math::ci_sqrt(e, squared.wide())
    );
    f32::from_bits(x87_quiet_bits(to_float(root).to_bits()))
}

// Typed from 00a3e5f0
/// The path's speed between the keys `first` and `second` at `ratio` (no engine-map name;
/// `thiscall(this, first, second, ratio)`, a float in ST0): the key type's first derivative (the
/// table at `011f3c18`; the Bezier keys' in place when the animation keys family is direct) into a
/// local vector, whose length (`(y*y + x*x) + z*z` stored as a float, through `_CIsqrt`) is the
/// answer, as a float.
pub fn speed(e: &mut Engine, this: Ptr, first: u32, second: u32, ratio: f32) -> f32 {
    if float_precision() {
        speed_in::<f32>(e, this.addr(), first, second, ratio)
    } else {
        speed_in::<f64>(e, this.addr(), first, second, ratio)
    }
}

/// [`length`] at precision `R`.
fn length_in<R: Real>(e: &mut Engine, this: Ptr, first: u32, second: u32, ratio: f32) -> f32 {
    let r = R::load(ratio.to_bits());
    let mut sum = R::ZERO;
    for i in 0..5u32 {
        let abscissa = R::load(e.mem.u32(ABSCISSAS.wrapping_add(4 * i)));
        let at = f32::from_bits(x87_quiet_bits((abscissa * r).store()));
        let v = typed_call!(FAMILY, 0x00a3_e5f0, speed(e, this, first, second, at));
        let weight = R::load(e.mem.u32(WEIGHTS.wrapping_add(4 * i)));
        sum = R::load((R::load(v.to_bits()) * weight + sum).store());
    }
    f32::from_bits(x87_quiet_bits((sum * r).store()))
}

// Typed from 00a3e680
/// The path's length from the key `first` towards `second` up to `ratio` (no engine-map name;
/// `thiscall(this, first, second, ratio)`, a float in ST0): five-point Gauss-Legendre quadrature of
/// the [`speed`] at the abscissas (`011a854c`) scaled by `ratio`, each weighted (`011a8538`) and
/// summed as a float, times `ratio`.
pub fn length(e: &mut Engine, this: Ptr, first: u32, second: u32, ratio: f32) -> f32 {
    if float_precision() {
        length_in::<f32>(e, this, first, second, ratio)
    } else {
        length_in::<f64>(e, this, first, second, ratio)
    }
}
