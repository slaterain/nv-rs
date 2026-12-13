use engine_core::prelude::*;
fn floor_bits(bits: u32) -> u32 {
    let e = exponent(bits);
    let shift = 0x17u32.wrapping_sub(e);
    let shift_sign = sar(shift, 31);
    let x = bits & !zero_mask(bits);
    let kept = !shift_sign & shift;
    let count = (!shift_sign & 0x17).wrapping_sub(kept);
    let mask = sar(0xff80_0000, count) | shift_sign;
    let carry = !((!mask & x).wrapping_sub(1));
    let sign_of_x = sar(x, 31);
    let sign_of_e = sar(e, 31);
    let mut result = carry & sar(0x80_0000, e) & sign_of_x;
    result = result.wrapping_add(x);
    result &= !sign_of_e;
    result &= mask;
    result | (sign_of_e & sign_of_x & 0xbf80_0000)
}
fn exponent(bits: u32) -> u32 {
    ((bits >> 23) & 0xff).wrapping_sub(0x7f)
}
fn sar(value: u32, count: u32) -> u32 {
    ((value as i32) >> (count & 31)) as u32
}
fn zero_mask(bits: u32) -> u32 {
    sar((bits & 0x7fff_ffff).wrapping_sub(1), 31)
}
// Typed from 00cbfd80
pub fn hk_math_hk_floor(_e: &mut Engine, value: f32) -> f32 {
    let bits = x87_quiet_bits(value.to_bits());
    f32::from_bits(x87_quiet_bits(floor_bits(bits)))
}
