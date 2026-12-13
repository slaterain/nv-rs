use engine_core::prelude::*;

// Typed from 00d9f6b0
pub fn calls_slot_zero_with_zero(e: &mut Engine, object: u32) -> u32 {
    e.vcall(object, 0, &args![0u32]).u32()
}
