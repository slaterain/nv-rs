use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d3fdf0
pub fn calls_on_a_non_null_object(
    e: &mut Engine,
    _unused_1: u32,
    _unused_2: u32,
    object: u32,
) -> u32 {
    if object != 0 {
        typed_call!(
            FAMILY,
            0x00db_0920,
            crate::havok::sdk::hkpboxboxmanifold::clear_zeroes_the_listed_fields_and_returns_this(
                e,
                Ptr::new(object)
            )
        );
    }
    object.wrapping_add(0x40)
}

// Typed from 00d3fe70
pub fn hands_its_four_words_to(
    e: &mut Engine,
    owner: u32,
    object: Ptr,
    receiver: u32,
    argument: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x00d3_fe10,
        crate::havok::dispatch_ops::support_92_fills_the_function_words::notifies_and_clears(
            e, owner, object, receiver, argument
        )
    )
}
