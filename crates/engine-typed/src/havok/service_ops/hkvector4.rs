use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00c7f4e0
pub fn hk_vector4_is_ok3(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    typed_call!(
        FAMILY,
        0x00c7_f4a0,
        crate::havok::dispatch_ops::hkvector4::the_finite_check_stops_at_the_first_infinity_or_nan(
            e, out, 3_i32, this
        )
    );
    out
}

// Typed from 00c7f500
pub fn is_ok3_and_the_four_lane_form_differ_in_the_last_lane(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00c7_f4a0,
        crate::havok::dispatch_ops::hkvector4::the_finite_check_stops_at_the_first_infinity_or_nan(
            e, out, 4_i32, this
        )
    );
    out
}
