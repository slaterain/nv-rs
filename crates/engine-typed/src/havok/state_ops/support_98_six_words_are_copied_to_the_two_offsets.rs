use engine_core::prelude::*;

// Typed from 00dd4b40
pub fn six_words_are_copied_to_the_two_offsets(e: &mut Engine, this: u32, source: u32) {
    for i in 0..6 {
        let word = e.mem.u32(source + 4 * i);
        e.mem.set_u32(this + 0x20 + 4 * i, word);
    }
}
