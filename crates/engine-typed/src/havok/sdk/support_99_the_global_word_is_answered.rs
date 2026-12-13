use engine_core::prelude::*;
const GLOBAL_WORD: u32 = 0x0126_9cd4;
// Typed from 00ddbeb0
pub fn the_global_word_is_answered(e: &mut Engine) -> u32 {
    e.global(GLOBAL_WORD)
}
