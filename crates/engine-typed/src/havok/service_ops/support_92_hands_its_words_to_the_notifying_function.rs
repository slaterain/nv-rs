use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d39130
pub fn hands_its_words_to_the_notifying_function(
    e: &mut Engine,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
) -> u32 {
    typed_call!(FAMILY,0x00d3_90e0, crate::havok::dispatch_ops::support_92_notifies_for_each_used_slot_and_clears_it::notifies_for_each_used_slot_and_clears_it(e, word_1, word_2, word_3, word_4))
}
