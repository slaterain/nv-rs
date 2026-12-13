use engine_core::prelude::*;

// Typed from 00da6e10
pub fn hands_its_last_two_words_to(e: &mut Engine, _unused_0: u32, first: u32, second: u32) -> u32 {
    e.call(0x00da_3510, &args![first, second]).u32()
}
