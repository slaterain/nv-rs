use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d66370
pub fn and_run_the_callbacks_on_this_minus_0x20(e: &mut Engine, this: Ptr, world: Ptr) {
    typed_call!(FAMILY,0x00d6_6250, crate::havok::dispatch_ops::support_95_removes_the_listeners_and_notifies_slot_8::removes_the_listeners_and_notifies_slot_8(e, Ptr::<()>::new(this.addr().wrapping_sub(0x20)), world));
}

// Typed from 00d66380
pub fn and_run_the_callbacks_on_this_minus_0x20_ov2(e: &mut Engine, this: Ptr, world: Ptr) {
    typed_call!(FAMILY,0x00d6_62c0, crate::havok::dispatch_ops::support_95_removes_the_listeners_and_notifies_slot_8::adds_the_listeners_and_notifies_slot_4(e, Ptr::<()>::new(this.addr().wrapping_sub(0x20)), world));
}
