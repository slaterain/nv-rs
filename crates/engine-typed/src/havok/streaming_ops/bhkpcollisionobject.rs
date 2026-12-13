use super::layouts::BhkNiCollisionObject;
use engine_core::prelude::*;
const BHK_NI_COLLISION_OBJECT_LOAD_BINARY: u32 = 0x00c6_c330;
const FIRST_NEW_STREAM_VERSION: u32 = 0x15;
const NI_COLLISION_OBJECT_LOAD_BINARY: u32 = 0x00a8_0fd0;
const BHK_NI_COLLISION_OBJECT_LINK_OBJECT: u32 = 0x00c6_bb70;
const NI_COLLISION_OBJECT_LINK_OBJECT: u32 = 0x00a8_0ff0;
// Typed from 00c87f60
pub fn bhk_p_collision_object_load_binary(
    e: &mut Engine,
    this: Ptr<BhkNiCollisionObject>,
    stream: Ptr,
) {
    let target = if e.mem.u32(stream.addr() + 4) < FIRST_NEW_STREAM_VERSION {
        NI_COLLISION_OBJECT_LOAD_BINARY
    } else {
        BHK_NI_COLLISION_OBJECT_LOAD_BINARY
    };
    e.call(target, &args![this, stream]);
}

// Typed from 00c87f80
pub fn bhk_p_collision_object_link_object(
    e: &mut Engine,
    this: Ptr<BhkNiCollisionObject>,
    stream: Ptr,
) {
    let target = if e.mem.u32(stream.addr() + 4) < FIRST_NEW_STREAM_VERSION {
        NI_COLLISION_OBJECT_LINK_OBJECT
    } else {
        BHK_NI_COLLISION_OBJECT_LINK_OBJECT
    };
    e.call(target, &args![this, stream]);
}
