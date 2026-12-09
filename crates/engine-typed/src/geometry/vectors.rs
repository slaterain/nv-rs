//! The four-float value NiMain works on (the point, vector and quaternion words): the sum and
//! difference of two of them (`00a6db70`, `00a6dba0`) and their equality and inequality
//! (`00a92660`, `00a926b0`).
//!
//! The arithmetic goes through the x87 helpers as the translations do, so both control words
//! (the main thread's 24-bit and the other threads' 53-bit) are the exe's.

use engine_core::ptr::Ptr;
use engine_core::x87::{x87_add, x87_load32, x87_m32, x87_store32, x87_sub};
use engine_core::Engine;

// Typed from 00a6db70
/// The sum of two four-float values, component by component: `out[i] = other[i] + this[i]`
/// (`FLD` of `other`, `FADD` of `this`, `FSTP` into `out`). Answers `out`.
pub fn add(e: &mut Engine, this: Ptr, out: Ptr, other: Ptr) -> Ptr {
    let (this, out, other) = (this.addr(), out.addr(), other.addr());
    for i in 0..4u32 {
        let sum = x87_add(
            x87_load32(e.mem.u32(other.wrapping_add(4 * i))),
            x87_m32(e.mem.u32(this.wrapping_add(4 * i))),
        );
        e.mem.set_u32(out.wrapping_add(4 * i), x87_store32(sum));
    }
    Ptr::new(out)
}

// Typed from 00a6dba0
/// The difference of two four-float values, component by component: `out[i] = this[i] -
/// other[i]` (`FLD` of `this`, `FSUB` of `other`, `FSTP` into `out`). Answers `out`.
pub fn subtract(e: &mut Engine, this: Ptr, out: Ptr, other: Ptr) -> Ptr {
    let (this, out, other) = (this.addr(), out.addr(), other.addr());
    for i in 0..4u32 {
        let difference = x87_sub(
            x87_load32(e.mem.u32(this.wrapping_add(4 * i))),
            x87_m32(e.mem.u32(other.wrapping_add(4 * i))),
        );
        e.mem
            .set_u32(out.wrapping_add(4 * i), x87_store32(difference));
    }
    Ptr::new(out)
}

// Typed from 00a92660
/// Whether the four floats at `this` equal the four at `other`, compared in order: 1 or 0. A NaN
/// is never equal, and the two zeros are.
pub fn equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    for i in 0..4u32 {
        let left = e.mem.f32(this.addr().wrapping_add(4 * i));
        let right = e.mem.f32(other.addr().wrapping_add(4 * i));
        if right != left {
            return false;
        }
    }
    true
}

// Typed from 00a926b0
/// The inequality of the four floats at `this` and `other`: 1 as soon as one pair differs (a NaN
/// differs from everything), otherwise 0.
pub fn unequal(e: &mut Engine, this: Ptr, other: Ptr) -> u32 {
    for i in 0..4u32 {
        let left = x87_load32(e.mem.u32(this.addr().wrapping_add(4 * i)));
        let right = x87_load32(e.mem.u32(other.addr().wrapping_add(4 * i)));
        if right != left {
            return 1;
        }
    }
    0
}
