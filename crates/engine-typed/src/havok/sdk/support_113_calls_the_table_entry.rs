use engine_core::prelude::*;
const PACK_TABLE: u32 = 0x011b_e488;
const BYTE_SCALE: u32 = 0x0101_e568;
fn scaled_fraction(e: &Engine, low: f32, high: f32, value: f32, scale: u32) -> f64 {
    let numerator = rounded(x87_load32(value.to_bits()) - x87_load32(low.to_bits()));
    let span = rounded(x87_m32(high.to_bits()) - x87_load32(low.to_bits()));
    rounded(rounded(numerator / span) * e.global::<f64>(scale))
}
fn truncating_fistp(value: f64) -> i32 {
    if value > -2_147_483_649.0 && value < 2_147_483_648.0 {
        engine_core::x87::fistp_chop(value)
    } else {
        i32::MIN
    }
}
const WORD_SCALE: u32 = 0x0102_17d0;
// Typed from 00e30f50
pub fn calls_the_table_entry(e: &mut Engine, kind: u32, first: u32, second: u32) -> u32 {
    let function = e.mem.u32(PACK_TABLE.wrapping_add(kind.wrapping_mul(4)));
    e.call(function, &args![first, second]).u32()
}

// Typed from 00e30f70
pub fn packs_a_byte(e: &mut Engine, low: f32, high: f32, value: f32) -> u8 {
    truncating_fistp(scaled_fraction(e, low, high, value, BYTE_SCALE)).to_le_bytes()[0]
}

// Typed from 00e30fb0
pub fn packs_a_word(e: &mut Engine, low: f32, high: f32, value: f32) -> u16 {
    u16::from_le_bytes(
        truncating_fistp(scaled_fraction(e, low, high, value, WORD_SCALE)).to_le_bytes()[..2]
            .try_into()
            .unwrap(),
    )
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}
