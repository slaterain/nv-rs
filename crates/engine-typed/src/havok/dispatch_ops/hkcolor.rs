use engine_core::prelude::*;

// Typed from 00cabb00
pub fn hk_color_rgb_from_chars(
    _e: &mut Engine,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) -> u32 {
    let mut packed = (fourth & 0xff) << 8;
    packed = packed.wrapping_add(first & 0xff) << 8;
    packed = packed.wrapping_add(second & 0xff) << 8;
    packed.wrapping_add(third & 0xff)
}
