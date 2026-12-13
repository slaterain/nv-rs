use super::enter_scope;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00c9f320
pub fn clears_the_slot_without_a_call_when_nothing_is_held(e: &mut Engine, this: u32, flag: u32) {
    let (word, saved) = enter_scope(e);
    if flag.to_le_bytes()[0] != 0 {
        let held = e.mem.u32(this + 0xc);
        if held != 0 {
            typed_call!(
                FAMILY,
                0x00c8_f670,
                crate::havok::object_ops::bhkrigidbody::frees_the_property_array_and_the_block(
                    e,
                    Ptr::new(held),
                    1u32
                )
            );
        }
        e.mem.set_u32(this + 0xc, 0);
    }
    e.mem.set_u32(word, saved);
}
