use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00cbc450
pub fn hk_memory_system_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00cb_bfe0,
        crate::havok::fields::hk_memory_system_destructor(e, this)
    );
    this
}
