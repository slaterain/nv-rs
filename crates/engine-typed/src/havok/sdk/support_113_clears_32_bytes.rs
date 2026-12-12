use engine_core::prelude::*;

// Typed from 00e39e50
pub fn clears_32_bytes(e: &mut Engine, this: Ptr) -> Ptr {
    for word in 0..8 {
        e.mem.set_u32(this.addr() + 4 * word, 0);
    }
    this
}
