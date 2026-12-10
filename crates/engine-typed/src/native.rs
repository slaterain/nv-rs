//! Native float maths for typed code that runs on main and on the AI threads (ADR-0014's float rule):
//! the running thread's x87 precision decides what a step of the exe's code rounds to, so a function
//! is written once over [`Real`] and run as `f32` on main (24 bits: every operation rounds to a float)
//! or as `f64` on the AI threads (53 bits: every operation rounds to a double, and only the exe's float
//! stores round to a float). Each is the exe's arithmetic on its thread, without the x87 helpers.
//!
//! This is the one shared place for that rule: typed code of any family that needs the per-thread
//! precision choice uses these, so there is a single module for it. Keep it small.

use engine_core::x87::{x87_add, x87_div, x87_load32, x87_mul, x87_sqrt, x87_store32, x87_sub};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Whether the running game thread computes at a float's precision: its x87 control word's precision
/// bits are 00 (main, once Direct3D set them).
#[inline]
pub(crate) fn float_precision() -> bool {
    engine_core::x87::control_word() & 0x0300 == 0
}

/// A float store of a double (`FSTP dword`): rounded to the nearest float.
#[allow(clippy::cast_possible_truncation)]
#[inline]
pub(crate) fn to_float(value: f64) -> f32 {
    value as f32
}

/// One arithmetic step's result rounded to a float's 24 bits (to nearest, ties to even, the
/// exponent kept), as the exe's x87 arithmetic rounds on the main thread. Infinities, NaNs and
/// zeros as they are.
#[inline]
pub(crate) fn round_to_24_bits(value: f64) -> f64 {
    let bits = value.to_bits();
    let exponent = (bits >> 52) & 0x7ff;
    if exponent == 0 || exponent == 0x7ff {
        return value;
    }
    const DROPPED: u64 = (1 << 29) - 1;
    const HALF: u64 = 1 << 28;
    let rest = bits & DROPPED;
    let kept = bits >> 29;
    let up = rest > HALF || (rest == HALF && kept & 1 != 0);
    f64::from_bits((kept + u64::from(up)) << 29)
}

/// The type one function computes in on the running thread ([`float_precision`]): `f32` or `f64`.
pub(crate) trait Real:
    Copy
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
{
    const ZERO: Self;
    const ONE: Self;
    /// `FLD dword` of a float's bits (or one as a memory operand).
    fn load(bits: u32) -> Self;
    /// `FSTP dword`: rounded to a float, as its bits.
    fn store(self) -> u32;
    /// `FSQRT` at this precision.
    fn sqrt(self) -> Self;
    /// The value as a double, for a callee that takes one.
    fn wide(self) -> f64;
    /// A callee's double result at this precision (rounded to a float on main).
    fn narrow(value: f64) -> Self;
}

impl Real for f32 {
    const ZERO: f32 = 0.0;
    const ONE: f32 = 1.0;
    #[inline]
    fn load(bits: u32) -> f32 {
        f32::from_bits(bits)
    }
    #[inline]
    fn store(self) -> u32 {
        self.to_bits()
    }
    #[inline]
    fn sqrt(self) -> f32 {
        f32::sqrt(self)
    }
    #[inline]
    fn wide(self) -> f64 {
        f64::from(self)
    }
    #[inline]
    fn narrow(value: f64) -> f32 {
        to_float(value)
    }
}

impl Real for f64 {
    const ZERO: f64 = 0.0;
    const ONE: f64 = 1.0;
    #[inline]
    fn load(bits: u32) -> f64 {
        f64::from(f32::from_bits(bits))
    }
    #[inline]
    fn store(self) -> u32 {
        to_float(self).to_bits()
    }
    #[inline]
    fn sqrt(self) -> f64 {
        f64::sqrt(self)
    }
    #[inline]
    fn wide(self) -> f64 {
        self
    }
    #[inline]
    fn narrow(value: f64) -> f64 {
        value
    }
}

/// A value on the main thread's x87 stack (an `f64` the x87 steps keep at 24 bits).
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub(crate) struct Main24(f64);

impl Add for Main24 {
    type Output = Main24;
    #[inline]
    fn add(self, other: Main24) -> Main24 {
        Main24(x87_add(self.0, other.0))
    }
}

impl Sub for Main24 {
    type Output = Main24;
    #[inline]
    fn sub(self, other: Main24) -> Main24 {
        Main24(x87_sub(self.0, other.0))
    }
}

impl Mul for Main24 {
    type Output = Main24;
    #[inline]
    fn mul(self, other: Main24) -> Main24 {
        Main24(x87_mul(self.0, other.0))
    }
}

impl Div for Main24 {
    type Output = Main24;
    #[inline]
    fn div(self, other: Main24) -> Main24 {
        Main24(x87_div(self.0, other.0))
    }
}

impl Neg for Main24 {
    type Output = Main24;
    /// `FCHS`: the sign flipped, NaNs too.
    #[inline]
    fn neg(self) -> Main24 {
        Main24(-self.0)
    }
}

impl Real for Main24 {
    const ZERO: Main24 = Main24(0.0);
    const ONE: Main24 = Main24(1.0);
    /// `FLD dword`: exact, a signalling NaN quieted.
    #[inline]
    fn load(bits: u32) -> Main24 {
        Main24(x87_load32(bits))
    }
    #[inline]
    fn store(self) -> u32 {
        x87_store32(self.0)
    }
    #[inline]
    fn sqrt(self) -> Main24 {
        Main24(x87_sqrt(self.0))
    }
    #[inline]
    fn wide(self) -> f64 {
        self.0
    }
    /// A double as the x87 holds it after `FLD qword` or as a memory operand: exact (each one the
    /// emission loads is a constant or an integer).
    #[inline]
    fn narrow(value: f64) -> Main24 {
        Main24(value)
    }
}
