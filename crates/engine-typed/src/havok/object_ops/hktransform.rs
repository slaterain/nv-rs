use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CONVERT_TO_TRANSFORM: u32 = 0x00ce_5300;
const TRANSFORM_SIZE: u32 = 0x40;
// Typed from 00cb22c0
pub fn multiplies_the_converted_source_by_the_other(
    e: &mut Engine,
    this: Ptr,
    source: Ptr,
    other: Ptr,
) {
    e.with_stack(TRANSFORM_SIZE, |e, temporary| {
        e.call(CONVERT_TO_TRANSFORM, &args![source, temporary]);
        typed_call!(
            FAMILY,
            0x00cb_2240,
            crate::havok::maths::set_mul(e, this, temporary, other)
        );
    });
}
