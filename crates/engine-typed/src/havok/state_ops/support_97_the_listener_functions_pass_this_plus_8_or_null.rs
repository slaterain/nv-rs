use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d9e280
pub fn the_listener_functions_pass_this_plus_8_or_null(e: &mut Engine, this: Ptr, arg: u32) {
    let listener = if this.addr() == 0 {
        0
    } else {
        this.addr().wrapping_add(8)
    };
    typed_call!(
        FAMILY,
        0x00c9_18e0,
        crate::havok::hkpworld_b::remove_world_post_simulation_listener(e, Ptr::new(arg), listener)
    );
}
