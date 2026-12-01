//! The main thread's x87 arithmetic for the emission ([`Main24`]): [`Real`] over engine-core's x87
//! steps (`x87_add`, `x87_sub`, `x87_mul`, `x87_div`, `x87_sqrt`, `x87_store32`), which round each
//! result to the running control word's precision with the x87's wide exponent kept (and its choice
//! of NaN), and only the float stores round into the float's range. Plain `f32` gives the same floats
//! while every result is normal; this also gives the exe's where a product or sum leaves the range (a
//! subnormal, or a value past the largest float that a later step or `_ftol2` reads). No second
//! rounding model: the type only adapts engine-core's steps to [`Real`], so the emission's functions
//! are written once for both threads.

use crate::native::Real;
use engine_core::x87::{x87_add, x87_div, x87_load32, x87_mul, x87_sqrt, x87_store32, x87_sub};
use std::ops::{Add, Div, Mul, Neg, Sub};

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
