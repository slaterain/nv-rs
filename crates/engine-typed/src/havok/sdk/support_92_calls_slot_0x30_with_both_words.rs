use engine_core::prelude::*;

// Typed from 00d21cc0
pub fn calls_slot_0x30_with_both_words(e: &mut Engine, object: u32, a: u32, b: u32) -> u32 {
    e.vcall(object, 0x30, &args![a, b]).u32()
}
