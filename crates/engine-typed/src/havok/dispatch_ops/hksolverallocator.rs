use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d5eda0
pub fn the_single_insert_passes_one_entry_to_the_insert_function(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    index: u32,
    source: u32,
) {
    typed_call!(
        FAMILY,
        0x00d5_ed80,
        crate::havok::object_ops::support_94_inserts_a_zero_third_word::inserts_a_zero_third_word(
            e, this, allocator, index, source, 1u32
        )
    );
}
