use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00ce52e0
pub fn decomposition_copies_three_vectors_and_reports_a_zero_flag_byte(
    e: &mut Engine,
    this: Ptr,
    input: Ptr,
) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), input.addr());
        typed_call!(FAMILY,0x00ce_5290, crate::havok::dispatch_ops::support_90_transform_is_built_from_the_product_and_the_translation::decomposition_result_block_is_the_exes_size(e, this, slot, input)).cast::<()>();
    });
}

// Typed from 00ce5300
pub fn transform_is_built_from_the_product_and_the_translation(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
) {
    typed_call!(FAMILY,0x00ce_51f0, crate::havok::dispatch_ops::support_90_transform_is_built_from_the_product_and_the_translation::transform_is_built_from_the_product_and_the_translation(e, this, out));
}
