use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00e3b630
pub fn sets_the_identity_then_calls(e: &mut Engine, this: Ptr, extra: u32) {
    let base = this.addr();
    for word in 0..12 {
        e.mem.set_u32(base + 0x20 + 4 * word, 0);
    }
    e.mem.set_u32(base + 0x20, 0x3f80_0000);
    e.mem.set_u32(base + 0x34, 0x3f80_0000);
    e.mem.set_u32(base + 0x48, 0x3f80_0000);
    typed_call!(
        FAMILY,
        0x00cb_2d90,
        crate::havok::maths::rotation_from_quaternion(e, Ptr::new(base + 0x50), Ptr::new(extra))
    );
}
