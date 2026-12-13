use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d083e0
pub fn the_adjusted_part_is_asked_for_its_word(e: &mut Engine, object: Ptr) -> u32 {
    let delta = e.mem.u8(object.addr() + 0x10) as i8 as i32 as u32;
    let part = object.addr().wrapping_add(delta);
    typed_call!(
        FAMILY,
        0x00cd_2a00,
        crate::havok::fields::hkpworldobject_read_field_136(e, Ptr::new(part))
    )
}
