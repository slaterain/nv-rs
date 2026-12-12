use engine_core::prelude::*;

// Typed from 00da6dc0
pub fn reorders_its_words(e: &mut Engine, _unused_0: u32, a: u32, b: u32, c: u32, d: u32) -> u32 {
    e.call(0x00da_42b0, &args![a, d, b, c]).u32()
}
