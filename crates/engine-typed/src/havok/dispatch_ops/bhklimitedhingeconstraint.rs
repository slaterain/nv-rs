use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CONSTRAINT_DESTRUCT: u32 = 0x00c8_9640;
const COUNT_LIMITED_HINGE: u32 = 0x0126_8318;
const VTABLE_LIMITED_HINGE: u32 = 0x010c_5ce4;
// Typed from 00caa140
pub fn bhk_limited_hinge_constraint_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_LIMITED_HINGE);
    typed_call!(
        FAMILY,
        0x00c8_76a0,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_kill(e, this.cast())
    );
    let count = e.mem.u32(COUNT_LIMITED_HINGE);
    e.mem.set_u32(COUNT_LIMITED_HINGE, count.wrapping_sub(1));
    e.call(CONSTRAINT_DESTRUCT, &args![this]);
}
