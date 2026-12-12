use engine_core::prelude::*;
const ATAN2_APPROXIMATION: u32 = 0x00cb_ff80;
// Typed from 00ce00f0
pub fn passes_both_floats_on_and_returns_the_result(
    e: &mut Engine,
    first: f32,
    second: f32,
) -> f32 {
    let first = x87_quiet_bits(first.to_bits());
    let second = x87_quiet_bits(second.to_bits());
    e.call(ATAN2_APPROXIMATION, &args![first, second]).f32()
}
