//! The main thread's x87 arithmetic for the emission ([`Main24`]): every step rounded to a float's 24
//! bits with the exponent kept, as the x87 keeps its wide exponent under the main thread's control
//! word, and only the float stores rounding into the float's range. Plain `f32` gives the same floats
//! while every result is normal; this also gives the exe's where a product or sum leaves the range
//! (a subnormal, or a value past the largest float that a later step or `_ftol2` reads).

use crate::native::{round_to_24_bits, to_float, Real};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// A value on the main thread's x87 stack: an `f64` whose significand fits in 24 bits.
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub(crate) struct Main24(f64);

/// The float a value is when it is one: a normal float, a zero, an infinity or a NaN.
#[inline]
fn as_float(value: f64) -> Option<f32> {
    let f = to_float(value);
    ((f64::from(f) == value && (f.is_normal() || f == 0.0 || !f.is_finite())) || value.is_nan())
        .then_some(f)
}

/// A correctly rounded float operation's result when both operands and the result are floats in
/// range (the x87's 24-bit result is then the same float), else the double's result rounded to 24
/// bits.
#[inline]
fn rounded(
    a: f64,
    b: f64,
    float: impl Fn(f32, f32) -> f32,
    double: impl Fn(f64, f64) -> f64,
) -> f64 {
    if let (Some(x), Some(y)) = (as_float(a), as_float(b)) {
        let r = float(x, y);
        if r.is_normal()
            || r == 0.0
            || r.is_nan()
            || (r.is_infinite() && !(x.is_finite() && y.is_finite()))
        {
            return f64::from(r);
        }
    }
    round_to_24_bits(double(a, b))
}

impl Add for Main24 {
    type Output = Main24;
    #[inline]
    fn add(self, other: Main24) -> Main24 {
        // A sum of two 24-bit values is exact in a double unless their exponents are far apart, and
        // then the smaller lies wholly below the 24-bit rounding point: one rounding either way.
        Main24(round_to_24_bits(self.0 + other.0))
    }
}

impl Sub for Main24 {
    type Output = Main24;
    #[inline]
    fn sub(self, other: Main24) -> Main24 {
        Main24(round_to_24_bits(self.0 - other.0))
    }
}

impl Mul for Main24 {
    type Output = Main24;
    #[inline]
    fn mul(self, other: Main24) -> Main24 {
        // Exact in a double (48 bits), then rounded once.
        Main24(round_to_24_bits(self.0 * other.0))
    }
}

impl Div for Main24 {
    type Output = Main24;
    #[inline]
    fn div(self, other: Main24) -> Main24 {
        Main24(rounded(self.0, other.0, |x, y| x / y, |x, y| x / y))
    }
}

impl Neg for Main24 {
    type Output = Main24;
    #[inline]
    fn neg(self) -> Main24 {
        Main24(-self.0)
    }
}

impl Real for Main24 {
    const ZERO: Main24 = Main24(0.0);
    const ONE: Main24 = Main24(1.0);
    #[inline]
    fn load(bits: u32) -> Main24 {
        Main24(f64::from(f32::from_bits(bits)))
    }
    #[inline]
    fn store(self) -> u32 {
        to_float(self.0).to_bits()
    }
    #[inline]
    fn sqrt(self) -> Main24 {
        Main24(rounded(self.0, 1.0, |x, _| x.sqrt(), |x, _| x.sqrt()))
    }
    #[inline]
    fn wide(self) -> f64 {
        self.0
    }
    #[inline]
    fn narrow(value: f64) -> Main24 {
        Main24(round_to_24_bits(value))
    }
}
