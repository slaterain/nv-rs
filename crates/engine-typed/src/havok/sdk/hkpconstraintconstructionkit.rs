use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d51720
pub fn hkp_constraint_construction_kit_begin(e: &mut Engine, this: Ptr, data: Ptr) {
    let scheme = typed_call!(
        FAMILY,
        0x00d5_04f0,
        crate::havok::scalar::get_scheme(e, data)
    )
    .addr();
    let at = this.addr();
    e.mem.set_u32(at + 4, scheme);
    e.mem.set_u32(at, data.addr());
    e.mem.set_u32(at + 8, 0);
    e.mem.set_u32(at + 0xc, 0);
    for offset in [0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x18, 0x19, 0x16, 0x17] {
        e.mem.set_u8(at + offset, 0);
    }
}
