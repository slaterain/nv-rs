use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d60aa0
pub fn hk_oarchive_write_array32u(e: &mut Engine, this: Ptr, data: Ptr, count: i32) {
    typed_call!(
        FAMILY,
        0x00d6_0600,
        crate::havok::dispatch_ops::hkoarchive::hk_oarchive_write_array_generic(
            e, this, data, 4i32, count
        )
    );
}

// Typed from 00d60b00
pub fn hk_oarchive_write_array_float32(e: &mut Engine, this: Ptr, data: Ptr, count: i32) {
    typed_call!(
        FAMILY,
        0x00d6_0600,
        crate::havok::dispatch_ops::hkoarchive::hk_oarchive_write_array_generic(
            e, this, data, 4i32, count
        )
    );
}
