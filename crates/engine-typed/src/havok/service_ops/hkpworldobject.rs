use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d08400
pub fn hkp_world_object_set_tree_data(e: &mut Engine, collidable: Ptr, value: u16) {
    let offset = i32::from(e.mem.i8(collidable.addr() + 0x10));
    let object = collidable.addr().wrapping_add(offset as u32);
    typed_call!(FAMILY,0x00cd_29f0, crate::havok::dispatch_ops::hkpworldobject::set_shape_answers_one_and_the_word_accessors_use_the_user_data_slot(e, Ptr::new(object), u32::from(value)));
}
