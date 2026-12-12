use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CONSTRAINT_DESTRUCTOR: u32 = 0x00c8_9640;
const COUNT_CLASS: u32 = 0x0126_8600;
const VTABLE_CLASS: u32 = 0x010c_9b0c;
// Typed from 00cc5e60
pub fn bhk_ragdoll_limits_constraint_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_CLASS);
    typed_call!(
        FAMILY,
        0x00c8_76a0,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_kill(e, this.cast())
    );
    let count: u32 = e.global(COUNT_CLASS);
    e.set_global(COUNT_CLASS, count.wrapping_sub(1));
    e.call(CONSTRAINT_DESTRUCTOR, &args![this]);
}
