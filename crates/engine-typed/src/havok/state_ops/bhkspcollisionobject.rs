use engine_core::prelude::*;
const COLLISION_OBJECT_LINK_OBJECT: u32 = 0x00c8_7f80;
const COLLISION_OBJECT_SAVE_BINARY: u32 = 0x00c6_5820;
// Typed from 00cb7600
pub fn bhk_sp_collision_object_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(COLLISION_OBJECT_LINK_OBJECT, &args![this, stream]);
}

// Typed from 00cb7620
pub fn bhk_sp_collision_object_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(COLLISION_OBJECT_SAVE_BINARY, &args![this, stream]);
}
