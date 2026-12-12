use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const TRANSFORM_SIZE: u32 = 0x40;
// Typed from 00cb2420
pub fn hk_transform_set_mul_mul_inverse(e: &mut Engine, this: Ptr, a: Ptr, b: Ptr) {
    e.with_stack(TRANSFORM_SIZE, |e, inverse| {
        typed_call!(
            FAMILY,
            0x00cb_21e0,
            crate::havok::maths::set_inverse(e, inverse, b)
        );
        typed_call!(
            FAMILY,
            0x00cb_2240,
            crate::havok::maths::set_mul(e, this, a, inverse)
        );
    });
}
