use engine_core::prelude::*;

// Typed from 00d4b380
pub fn hands_the_object_to_and_answers_its_result(e: &mut Engine, object: Ptr) -> u32 {
    e.call(0x00d5_6800, &args![object]).u32()
}
