use engine_core::prelude::*;

// Typed from 00da0ba0
pub fn two_equal_indices_make_a_triangle_degenerate(e: &mut Engine, out: u32, words: u32) -> u32 {
    let first = e.mem.u32(words);
    let second = e.mem.u32(words + 4);
    let same = first == second || {
        let third = e.mem.u32(words + 8);
        first == third || second == third
    };
    e.mem.set_u8(out, u8::from(same));
    out
}
