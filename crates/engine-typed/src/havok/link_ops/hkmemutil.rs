use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d2cc70
pub fn hk_mem_util_mem_move(e: &mut Engine, destination: u32, source: u32, bytes: u32) {
    if destination > source {
        e.call(0x00d2_cb70, &args![destination, source, bytes]);
    } else if destination < source {
        typed_call!(
            FAMILY,
            0x00d2_caa0,
            crate::havok::dispatch_ops::hkmemutil::hk_mem_util_mem_cpy(
                e,
                Ptr::new(destination),
                Ptr::new(source),
                bytes
            )
        );
    }
}
