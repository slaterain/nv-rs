use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00c9ea90
pub fn world_object_style_constructors_fill_the_phantom(
    e: &mut Engine,
    this: Ptr,
    argument: u32,
) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00cd_2ce0,
        crate::havok::sdk::hkpworldobject::hkp_world_object_construct(
            e,
            this,
            Ptr::new(argument),
            2u32
        )
    );
    e.mem.set_u32(base, 0x010c_7214);
    e.mem.set_u32(base + 0x8c, 0);
    e.mem.set_u32(base + 0x90, 0);
    e.mem.set_u32(base + 0x94, 0x8000_0000);
    e.mem.set_u32(base + 0x98, 0);
    e.mem.set_u32(base + 0x9c, 0);
    e.mem.set_u32(base + 0xa0, 0x8000_0000);
    e.mem.set_u8(
        base + 0x20,
        (base.to_le_bytes()[0]).wrapping_sub((base + 0x10).to_le_bytes()[0]),
    );
    this
}
