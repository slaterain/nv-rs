use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const COLOR_SCALE: u32 = 0x0101_e568;
const FLOAT_TO_INT: u32 = 0x00cb_fef0;
// Typed from 00cabb30
pub fn hk_color_rgb_from_floats(
    e: &mut Engine,
    first: f32,
    second: f32,
    third: f32,
    fourth: f32,
) -> u32 {
    let mut converted = [0u32; 4];
    for (slot, value) in [(3, fourth), (0, first), (1, second), (2, third)] {
        let scale: f64 = e.global(COLOR_SCALE);
        let scaled = crate::native::to_float(f64::from(x87_quiet(value)) * scale);
        converted[slot] = e.call(FLOAT_TO_INT, &args![scaled]).u32();
    }
    typed_call!(
        FAMILY,
        0x00ca_bb00,
        crate::havok::dispatch_ops::hkcolor::hk_color_rgb_from_chars(
            e,
            converted[0],
            converted[1],
            converted[2],
            converted[3]
        )
    )
}
