use engine_core::prelude::*;

// Typed from 00d9ec10
pub fn swaps_three_words(e: &mut Engine, this: Ptr, other: Ptr) {
    for offset in [0u32, 4, 8] {
        let mine = e.mem.u32(this.addr() + offset);
        let theirs = e.mem.u32(other.addr() + offset);
        e.mem.set_u32(this.addr() + offset, theirs);
        e.mem.set_u32(other.addr() + offset, mine);
    }
}
