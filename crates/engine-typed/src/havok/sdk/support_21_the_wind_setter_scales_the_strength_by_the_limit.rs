use engine_core::prelude::*;
const WIND_PHASE: u32 = 0x0126_7c18;
const WIND_STRENGTH: u32 = 0x0126_7c14;
const WIND_STRENGTH_LIMIT: u32 = 0x011b_02dc;
// Typed from 00c74550
pub fn the_wind_setter_scales_the_strength_by_the_limit(e: &mut Engine, strength: f32, phase: f32) {
    let limit = e.mem.u32(WIND_STRENGTH_LIMIT);
    let product = rounded(x87_load32(limit) * x87_m32(strength.to_bits()));
    e.mem.set_u32(WIND_STRENGTH, store_float(product));
    e.mem.set_u32(WIND_PHASE, x87_quiet_bits(phase.to_bits()));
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
