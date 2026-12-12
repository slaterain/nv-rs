use engine_core::prelude::*;
const HALF: u32 = 0x0101_6248;
// Typed from 00dd5150
pub fn the_unit_defaults_and_the_word_copy(e: &mut Engine, this: u32, _unused_0: u32) {
    for i in 0..5 {
        e.mem.set_u32(this + 4 * i, 1.0f32.to_bits());
    }
    let half = x87_quiet_bits(e.mem.u32(HALF));
    e.mem.set_u32(this + 0x14, half);
}
