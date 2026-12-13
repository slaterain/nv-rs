use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00e4ae00
pub fn insert_is_a_splice_without_removal(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    index: u32,
    items: u32,
    count: u32,
) {
    typed_call!(FAMILY,0x00e4_aaa0, crate::havok::sdk::support_116_insert_shifts_the_tail_and_copies_the_new_elements::insert_shifts_the_tail_and_copies_the_new_elements(e, this, allocator, index as i32, 0u32 as i32, items, count as i32));
}
