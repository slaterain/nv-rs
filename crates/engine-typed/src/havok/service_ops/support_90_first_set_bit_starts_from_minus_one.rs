use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00cf5880
pub fn first_set_bit_starts_from_minus_one(e: &mut Engine, this: Ptr) -> i32 {
    typed_call!(FAMILY,0x00cf_5840, crate::havok::dispatch_ops::support_90_constructor_writes_the_final_tables_and_numbers::next_set_bit_walks_up_to_the_count(e, this, -1_i32))
}
