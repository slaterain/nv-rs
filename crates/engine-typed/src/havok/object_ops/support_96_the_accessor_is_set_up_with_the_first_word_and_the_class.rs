use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d873f0
pub fn the_accessor_is_set_up_with_the_first_word_and_the_class(
    e: &mut Engine,
    this: u32,
    destination: u32,
) -> u32 {
    let member = e.mem.u32(this + 4);
    let class = typed_call!(
        FAMILY,
        0x00d8_6910,
        crate::havok::fields::hk_class_member_get_struct_class(e, Ptr::new(member))
    );
    let first = e.mem.u32(this);
    typed_call!(
        FAMILY,
        0x00d8_73b0,
        crate::havok::member_access::bind_class(e, Ptr::new(destination), first, class)
    );
    destination
}
