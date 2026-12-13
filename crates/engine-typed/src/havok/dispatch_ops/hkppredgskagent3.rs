use engine_core::prelude::*;

// Typed from 00d418b0
pub fn forwards_its_words_in_order(e: &mut Engine, a: u32, b: u32, c: u32, d: u32) -> u32 {
    e.call(0x00d4_1860, &args![a, b, c, d]).u32()
}
