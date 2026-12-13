use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BOUND_SCALE_DOUBLE: u32 = 0x0109_1c00;
const QUERY_RECURSE: u32 = 0x00e6_5140;
const TWO_DOUBLE: u32 = 0x0101_1590;
// Typed from 00e65d90
pub fn the_setup_makes_the_scale_and_the_bounds_and_runs_the_query(
    e: &mut Engine,
    this: Ptr,
    shape: Ptr,
    settings: Ptr,
    stack: u32,
) {
    let t = this.addr();
    let shape = shape.addr();
    e.mem.set_u32(t + 0x40, stack);
    let divisor = x87_load32(e.mem.u32(shape + 0x1c));
    let scale_bits = store_float(rounded(1.0 / divisor));
    e.mem.set_u32(t + 0x10, scale_bits);
    for word in 0..4 {
        let bits = e.mem.u32(shape + 0x10 + 4 * word);
        e.mem.set_u32(t + 0x20 + 4 * word, bits);
    }
    e.mem.set_u8(t + 0xc0, 0);
    let scale = x87_load32(e.mem.u32(t + 0x10));
    let product = rounded(scale * e.mem.f64(BOUND_SCALE_DOUBLE));
    for word in 0..4 {
        let bits = e.mem.u32(settings.addr() + 4 * word);
        e.mem.set_u32(t + 0xb0 + 4 * word, bits);
    }
    let half_range = x87_load32(store_float(product));
    let two = e.mem.f64(TWO_DOUBLE);
    e.mem.set_u32(t + 0x30, 0xffff_ffff);
    e.mem.set_u32(t + 0xac, 0);
    let lower = store_float(rounded(-half_range * two));
    let upper = store_float(rounded(half_range * two));
    for pair in 0..13 {
        e.mem.set_u32(t + 0x44 + 8 * pair, x87_quiet_bits(lower));
        e.mem.set_u32(t + 0x48 + 8 * pair, x87_quiet_bits(upper));
    }
    let code = e.mem.u32(shape + 0x20);
    e.with_stack(0x18, |e, state| {
        e.call(QUERY_RECURSE, &args![this, state, code]);
    });
}

// Typed from 00e65ea0
pub fn release_frees_an_owned_array_only(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(t + 0x3c);
    e.mem.set_u32(t + 0x38, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(t + 0x34);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(4)],
        );
    }
    e.mem.set_u32(t + 0x3c, 0x8000_0000);
    e.mem.set_u32(t + 0x34, 0);
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
