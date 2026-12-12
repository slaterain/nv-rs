use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d47fd0
pub fn destructs_with_the_flag_word_zero(e: &mut Engine, object: Ptr) -> Ptr {
    typed_call!(FAMILY,0x00d4_7fe0, crate::havok::dispatch_ops::support_93_destructs_the_elements_then_frees_the_block::destructs_the_elements_then_frees_the_block(e, object, 0)).cast::<()>()
}
