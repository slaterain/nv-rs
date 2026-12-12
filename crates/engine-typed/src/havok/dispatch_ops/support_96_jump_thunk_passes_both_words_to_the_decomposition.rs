use engine_core::prelude::*;
const DECOMPOSE_4X4_COL_TRANSFORM: u32 = 0x00d7_2e90;
// Typed from 00d73380
pub fn jump_thunk_passes_both_words_to_the_decomposition(
    e: &mut Engine,
    matrix: u32,
    decomposition: u32,
) {
    e.call(DECOMPOSE_4X4_COL_TRANSFORM, &args![matrix, decomposition]);
}

// Typed from 00d73400
pub fn clearing_functions_zero_four_words(e: &mut Engine, this: Ptr) -> u32 {
    for offset in [0u32, 4, 8, 0xc] {
        e.mem.set_u32(this.addr().wrapping_add(offset), 0);
    }
    0
}
