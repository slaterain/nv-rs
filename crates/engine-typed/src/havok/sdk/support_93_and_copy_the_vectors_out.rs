use engine_core::prelude::*;

// Typed from 00d4f7f0
pub fn and_copy_the_vectors_out(e: &mut Engine, this: Ptr, out: Ptr) {
    for (from, to) in [(0x20u32, 0u32), (0x30, 0x10), (0x40, 0x20)] {
        for lane in 0..4 {
            let bits = e.mem.u32(this.addr() + from + lane * 4);
            e.mem.set_u32(out.addr() + to + lane * 4, bits);
        }
    }
}
