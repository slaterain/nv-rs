use engine_core::prelude::*;

// Typed from 00d1f1c0
pub fn hands_the_object_to_the_callee(e: &mut Engine, object: Ptr) -> u32 {
    e.call(0x00c9_d340, &args![object.addr()]).u32()
}
