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
// Typed from 00d647b0
pub fn runs_for_each_world_on_this_minus_8(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    let mut container = e.mem.u32(at.wrapping_add(0x1c));
    if container == 0 || e.mem.i32(container.wrapping_add(0x70)) <= 0 {
        return;
    }
    let mut index = 0u32;
    loop {
        let worlds = e.mem.u32(container.wrapping_add(0x6c));
        let world = e.mem.u32(worlds.wrapping_add(index.wrapping_mul(4)));
        typed_call!(FAMILY,0x00d6_4650, crate::havok::scene_ops::support_95_keeps_a_record_and_replays_every_entity::keeps_a_record_and_replays_every_entity(e, Ptr::<()>::new(at.wrapping_sub(8)), Ptr::new(world)));
        container = e.mem.u32(at.wrapping_add(0x1c));
        index = index.wrapping_add(1);
        if (index as i32) >= e.mem.i32(container.wrapping_add(0x70)) {
            break;
        }
    }
}

// Typed from 00d647f0
pub fn runs_on_this_minus_0x20(e: &mut Engine, this: Ptr, world: Ptr) {
    typed_call!(FAMILY,0x00d6_4650, crate::havok::scene_ops::support_95_keeps_a_record_and_replays_every_entity::keeps_a_record_and_replays_every_entity(e, Ptr::<()>::new(this.addr().wrapping_sub(0x20)), world));
}

// Typed from 00d649f0
pub fn and_pass_the_adjusted_listener(e: &mut Engine, this: Ptr, world: Ptr) {
    let listener = adjusted_listener(this);
    typed_call!(
        FAMILY,
        0x00c9_3920,
        crate::havok::hkpworld_b::add_world_post_simulation_listener(e, world, listener)
    );
}

// Typed from 00d64a20
pub fn and_pass_the_adjusted_listener_ov2(e: &mut Engine, this: Ptr, world: Ptr) {
    let listener = adjusted_listener(this);
    typed_call!(
        FAMILY,
        0x00c9_18e0,
        crate::havok::hkpworld_b::remove_world_post_simulation_listener(e, world, listener)
    );
}
