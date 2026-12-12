use engine_core::prelude::*;

// Typed from 00d5ed80
pub fn inserts_a_zero_third_word(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) {
    e.call(
        0x00d5_ecc0,
        &args![this, first, second, 0u32, third, fourth],
    );
}
