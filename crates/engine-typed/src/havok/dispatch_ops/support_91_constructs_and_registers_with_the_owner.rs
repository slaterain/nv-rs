use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d0a2d0
pub fn constructs_and_registers_with_the_owner(
    e: &mut Engine,
    this: Ptr,
    owner: u32,
    flag: u8,
) -> Ptr {
    let base = this.addr();
    e.mem.set_u16(base + 6, 1);
    e.mem.set_u32(base + 0xc, 0);
    e.mem.set_u32(base + 0x10, 0);
    e.mem.set_u32(base + 0x14, 0x0102_f13c);
    e.mem.set_u32(base + 0x18, 0x0104_e3d0);
    e.mem.set_u32(base + 0x1c, owner);
    e.mem.set_u32(base, 0x010c_d278);
    e.mem.set_u32(base + 0x14, 0x010c_d25c);
    e.mem.set_u32(base + 0x18, 0x010c_d244);
    e.mem.set_u8(base + 0x20, 1);
    e.mem.set_u8(base + 0x21, flag);
    e.mem.set_u32(base + 8, 0);
    let owner = e.mem.u32(base + 0x1c);
    typed_call!(
        FAMILY,
        0x00c9_3820,
        crate::havok::hkpworld_b::push_entity_listener(e, Ptr::new(owner), base + 0x14)
    );
    let owner = e.mem.u32(base + 0x1c);
    typed_call!(
        FAMILY,
        0x00c9_3860,
        crate::havok::hkpworld_b::push_phantom_listener(e, Ptr::new(owner), base + 0x18)
    );
    this
}
