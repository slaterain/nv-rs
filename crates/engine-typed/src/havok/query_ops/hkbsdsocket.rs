use engine_core::prelude::*;

// Typed from 00da2eb0
pub fn is_digit(e: &mut Engine, character: u32, out: u32) -> u32 {
    let digit = character.wrapping_sub(0x30) <= 9;
    e.mem.set_u8(out, u8::from(digit));
    out
}
