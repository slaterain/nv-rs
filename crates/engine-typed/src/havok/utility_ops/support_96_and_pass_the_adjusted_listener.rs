use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn adjusted_listener(this: Ptr) -> u32 {
    if this.addr().wrapping_sub(0x20) != 0 {
        this.addr().wrapping_add(8)
    } else {
        0
    }
}
// Typed from 00d6a220
pub fn and_pass_the_adjusted_listener(e: &mut Engine, this: Ptr, world: Ptr) {
    let listener = adjusted_listener(this);
    typed_call!(
        FAMILY,
        0x00c9_3920,
        crate::havok::hkpworld_b::add_world_post_simulation_listener(e, world, listener)
    );
}

// Typed from 00d6a250
pub fn and_pass_the_adjusted_listener_ov2(e: &mut Engine, this: Ptr, world: Ptr) {
    let listener = adjusted_listener(this);
    typed_call!(
        FAMILY,
        0x00c9_18e0,
        crate::havok::hkpworld_b::remove_world_post_simulation_listener(e, world, listener)
    );
}
