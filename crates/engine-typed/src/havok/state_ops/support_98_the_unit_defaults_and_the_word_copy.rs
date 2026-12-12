use engine_core::prelude::*;

// Typed from 00dd5170
pub fn the_unit_defaults_and_the_word_copy(e: &mut Engine, this: u32, source: u32) {
    for i in 0..6 {
        let word = e.mem.u32(source + 4 * i);
        e.mem.set_u32(this + 8 + 4 * i, word);
    }
}
