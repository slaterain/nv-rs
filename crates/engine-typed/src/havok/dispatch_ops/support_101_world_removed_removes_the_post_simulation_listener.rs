use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00de2980
pub fn world_removed_removes_the_post_simulation_listener(e: &mut Engine, this: Ptr, world: u32) {
    let viewer = this.addr().wrapping_sub(0x20);
    let listener = if viewer != 0 {
        this.addr().wrapping_add(8)
    } else {
        0
    };
    typed_call!(
        FAMILY,
        0x00c9_18e0,
        crate::havok::hkpworld_b::remove_world_post_simulation_listener(
            e,
            Ptr::new(world),
            listener
        )
    );
}
