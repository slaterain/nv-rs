use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d86960
pub fn hk_class_member_get_attribute(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    let attributes = e.mem.u32(this.addr() + 0x14);
    if attributes == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x00d4_6cf0,
        crate::havok::reflection::hk_custom_attributes_get_attribute(e, Ptr::new(attributes), name)
    )
}
