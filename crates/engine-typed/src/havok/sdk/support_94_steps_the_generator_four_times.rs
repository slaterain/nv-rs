use engine_core::prelude::*;
const TWO_POW_32: u32 = 0x0109_9378;
const TWO_POW_MINUS_32: u32 = 0x0102_29c0;
// Typed from 00d5d660
pub fn steps_the_generator_four_times(e: &mut Engine, this: Ptr, out: Ptr) {
    let scale = e.mem.f64(TWO_POW_MINUS_32);
    for lane in 0..4u32 {
        let seed = e
            .mem
            .u32(this.addr() + 4)
            .wrapping_mul(0x0019_660d)
            .wrapping_add(0x3c6e_f35f);
        e.mem.set_u32(this.addr() + 4, seed);
        let mut value = f64::from(seed as i32);
        if (seed as i32) < 0 {
            value = rounded(value + x87_m32(e.mem.u32(TWO_POW_32)));
        }
        let product = rounded(value * scale);
        e.mem.set_u32(out.addr() + lane * 4, store_float(product));
    }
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
