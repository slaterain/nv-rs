use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d69000
pub fn thunk_adds_the_world_to_the_viewer_at_minus_0x20(e: &mut Engine, this: Ptr, world: u32) {
    typed_call!(FAMILY,0x00d6_8e60, crate::havok::dispatch_ops::support_96_add_world_registers_listeners_keeps_a_record_and_announces_every_entity::add_world_registers_listeners_keeps_a_record_and_announces_every_entity(e, Ptr::<()>::new(this.addr().wrapping_sub(0x20)), world));
}
