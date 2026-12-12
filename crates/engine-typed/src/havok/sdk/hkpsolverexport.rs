use engine_core::prelude::*;
const EXPORT_IMPULSES_AND_RHS: u32 = 0x00de_f570;
// Typed from 00df0680
pub fn hk_export_impulses_and_rhs(
    e: &mut Engine,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
) {
    e.call(
        EXPORT_IMPULSES_AND_RHS,
        &args![word_1, word_2, word_3, word_4],
    );
}
