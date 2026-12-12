use engine_core::prelude::*;

// Typed from 00dd4b10
pub fn six_words_are_copied_to_the_two_offsets(e: &mut Engine, this: u32, source: u32) {
    for i in 0..6 {
        let word = e.mem.u32(source + 4 * i);
        e.mem.set_u32(this + 8 + 4 * i, word);
    }
}
