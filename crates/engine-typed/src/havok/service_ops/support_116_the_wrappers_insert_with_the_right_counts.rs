use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00e5c420
pub fn the_wrappers_insert_with_the_right_counts(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    index: u32,
    items: u32,
    count: u32,
) {
    typed_call!(FAMILY,0x00e5_c370, crate::havok::dispatch_ops::support_116_insert_shifts_the_tail_by_32_byte_elements::insert_shifts_the_tail_by_32_byte_elements(e, this, allocator, index as i32, 0_i32, items, count as i32));
}
