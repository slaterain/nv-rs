use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d67150
pub fn and_run_the_callbacks_on_this_minus_0x20(e: &mut Engine, this: Ptr, world: Ptr) {
    typed_call!(FAMILY,0x00d6_6f30, crate::havok::dispatch_ops::support_95_removes_the_listeners_and_notifies_slot_8_for_every_entity::removes_the_listeners_and_notifies_slot_8_for_every_entity(e, Ptr::<()>::new(this.addr().wrapping_sub(0x20)), world));
}

// Typed from 00d67160
pub fn and_run_the_callbacks_on_this_minus_0x20_ov2(e: &mut Engine, this: Ptr, world: Ptr) {
    typed_call!(FAMILY,0x00d6_7020, crate::havok::dispatch_ops::support_95_removes_the_listeners_and_notifies_slot_8_for_every_entity::adds_the_listeners_and_notifies_slot_4_and_skips_a_null_island(e, Ptr::<()>::new(this.addr().wrapping_sub(0x20)), world));
}
