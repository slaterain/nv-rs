use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00dcc5c0
pub fn the_float_and_double_readers_store_what_the_number_reader_answers(
    e: &mut Engine,
    this: u32,
    out: u32,
) -> u32 {
    let reader = e.mem.u32(this + 8);
    let value = typed_call!(FAMILY,0x00dc_c3b0, crate::havok::service_ops::support_98_a_leading_sign_and_point_are_a_number::a_leading_sign_and_point_are_a_number(e, reader));
    e.mem.set_u32(out, value.to_bits());
    this
}

// Typed from 00dcc5e0
pub fn the_float_and_double_readers_store_what_the_number_reader_answers_ov2(
    e: &mut Engine,
    this: u32,
    out: u32,
) -> u32 {
    let reader = e.mem.u32(this + 8);
    let value = typed_call!(FAMILY,0x00dc_c3b0, crate::havok::service_ops::support_98_a_leading_sign_and_point_are_a_number::a_leading_sign_and_point_are_a_number(e, reader));
    e.mem.set_f64(out, x87_load32(value.to_bits()));
    this
}
