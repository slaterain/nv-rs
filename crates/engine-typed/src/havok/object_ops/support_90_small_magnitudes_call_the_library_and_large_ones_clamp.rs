use engine_core::prelude::*;
const ARC_FUNCTION: u32 = 0x00ec_9650;
const ONE: u32 = 0x0101_2068;
const OTHER_RESULT: u32 = 0x0101_6b78;
const POSITIVE_RESULT: u32 = 0x0101_ff38;
// Typed from 00ce0c40
pub fn small_magnitudes_call_the_library_and_large_ones_clamp(e: &mut Engine, x: f32) -> f32 {
    let loaded = x87_load32(x.to_bits());
    let magnitude = x87_load32(store_float(loaded.abs()));
    let one: f32 = e.global(ONE);
    // FCOMP then TEST AH,1: taken when the magnitude is below 1.0 or unordered.
    if !magnitude
        .partial_cmp(&f64::from(one))
        .is_some_and(|o| o.is_ge())
    {
        let result = e.call(ARC_FUNCTION, &args![loaded]).f64();
        return f32::from_bits(store_float(result));
    }
    let bits = if 0.0 < loaded {
        e.mem.u32(POSITIVE_RESULT)
    } else {
        e.mem.u32(OTHER_RESULT)
    };
    f32::from_bits(x87_quiet_bits(bits))
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
