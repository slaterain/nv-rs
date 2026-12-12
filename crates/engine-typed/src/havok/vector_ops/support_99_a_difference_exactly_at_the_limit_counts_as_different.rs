use engine_core::prelude::*;
const SAME_DISTANCE: u32 = 0x0101_7d00;
fn compare_flags(a: f64, b: f64) -> u8 {
    if a.is_nan() || b.is_nan() {
        0x45
    } else if a > b {
        0
    } else if a < b {
        0x01
    } else {
        0x40
    }
}
fn test_parity_even(ah: u8, mask: u8) -> bool {
    (ah & mask).count_ones() % 2 == 0
}
// Typed from 00ddce80
pub fn a_difference_exactly_at_the_limit_counts_as_different(
    e: &mut Engine,
    out: u32,
    a: u32,
    b: u32,
) -> u32 {
    let first = x87_load32(e.mem.u32(a + 8));
    let difference = store_float(rounded(first - x87_m32(e.mem.u32(b + 8))));
    let magnitude = store_float(x87_load32(difference).abs());
    let limit = x87_m32(e.mem.u32(SAME_DISTANCE));
    let flags = compare_flags(x87_load32(magnitude), limit);
    let different = test_parity_even(flags, 5);
    e.mem.set_u8(out, u8::from(different));
    out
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
