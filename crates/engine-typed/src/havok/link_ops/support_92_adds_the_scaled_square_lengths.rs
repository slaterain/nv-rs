use engine_core::prelude::*;

// Typed from 00d284f0
pub fn adds_the_scaled_square_lengths(e: &mut Engine, base: Ptr, x: f32) -> f32 {
    let square_sum = |e: &Engine, at: u32| {
        let squares = [0u32, 1, 2].map(|lane| {
            let value = e.mem.f32(at + lane * 4);
            value * value
        });
        squares[2] + (squares[1] + squares[0])
    };
    let loaded = x87_load32(x.to_bits());
    let squared = rounded(loaded * loaded);
    let first = square_sum(e, base.addr() + 0xd0);
    let second = square_sum(e, base.addr() + 0xe0);
    let product = rounded(squared * x87_m32(second.to_bits()));
    let total = rounded(product + x87_m32(first.to_bits()));
    f32::from_bits(x87_quiet_bits(store_float(total)))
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
