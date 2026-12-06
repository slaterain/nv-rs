//! The constructors and length of `CVec`, a vector with up to five components.

use crate::crt;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_add, x87_load32, x87_m32, x87_mul, x87_store32};
use engine_core::{typed_call, Engine};

const COUNT: u32 = 0x14;

fn clear_components(e: &mut Engine, this: Ptr) {
    for offset in [0x10, 0x0c, 8, 4, 0] {
        e.mem.set_u32(this.addr().wrapping_add(offset), 0);
    }
}

// Typed from 00b3c470
/// Constructs a zero `CVec` with three components.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    clear_components(e, this);
    e.mem.set_i32(this.addr().wrapping_add(COUNT), 3);
    this
}

// Typed from 00b3c4b0
/// Constructs a zero `CVec` with the requested component count, capped at five.
pub fn construct_sized(e: &mut Engine, this: Ptr, count: i32) -> Ptr {
    clear_components(e, this);
    e.mem.set_i32(this.addr().wrapping_add(COUNT), count.min(5));
    this
}

// Typed from 00b3c5a0
/// Computes the length, storing the running sum of squares as a float after each component.
pub fn length(e: &mut Engine, this: Ptr) -> f32 {
    let base = this.addr();
    let mut sum = 0;
    for index in 0..e.mem.i32(base.wrapping_add(COUNT)) {
        let component = e.mem.u32(base.wrapping_add((index as u32).wrapping_mul(4)));
        let square = x87_mul(x87_load32(component), x87_m32(component));
        sum = x87_store32(x87_add(square, x87_m32(sum)));
    }
    let result = typed_call!(
        crt::FAMILY,
        0x00ec_6054,
        crt::math::sqrt(e, x87_load32(sum))
    );
    f32::from_bits(x87_store32(result))
}
