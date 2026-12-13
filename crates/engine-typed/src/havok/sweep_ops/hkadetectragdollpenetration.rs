use engine_core::prelude::*;

// Typed from 00d1f9f0
pub fn the_record_constructor_sets_words_and_clears_two_vectors(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    e.mem.set_u16(me, 0);
    e.mem.set_u16(me + 2, 1);
    for word in 0..4 {
        e.mem.set_u32(me + 0x10 + 4 * word, 0);
        e.mem.set_u32(me + 0x20 + 4 * word, 0);
    }
    this
}
