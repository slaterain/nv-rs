use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const TRANSLATION_COLUMN: u32 = 0x0126_7e30;
// Typed from 00d73390
pub fn matrix_is_copied_completed_and_decomposed(e: &mut Engine, source: u32, decomposition: u32) {
    e.with_stack(0x40, |e, matrix| {
        let matrix = matrix.addr();
        for offset in (0..0x30).step_by(4) {
            let word = e.mem.u32(source.wrapping_add(offset));
            e.mem.set_u32(matrix + offset, word);
        }
        for offset in (0..0x10).step_by(4) {
            let word = e.mem.u32(TRANSLATION_COLUMN + offset);
            e.mem.set_u32(matrix + 0x30 + offset, word);
        }
        typed_call!(FAMILY,0x00de_8f10, crate::havok::matrix_four::set_homogeneous_column(e, Ptr::new(matrix)));
        typed_call!(FAMILY,0x00d7_3380, crate::havok::dispatch_ops::support_96_jump_thunk_passes_both_words_to_the_decomposition::jump_thunk_passes_both_words_to_the_decomposition(e, matrix, decomposition));
    });
}

// Typed from 00d73410
pub fn clearing_functions_zero_four_words(e: &mut Engine, this: Ptr) -> Ptr {
    for offset in [0u32, 4, 8, 0xc] {
        e.mem.set_u32(this.addr().wrapping_add(offset), 0);
    }
    typed_call!(FAMILY,0x00d7_3400, crate::havok::dispatch_ops::support_96_jump_thunk_passes_both_words_to_the_decomposition::clearing_functions_zero_four_words(e, this));
    this
}
