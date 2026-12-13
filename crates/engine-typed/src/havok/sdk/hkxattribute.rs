use engine_core::prelude::*;
const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;
// Typed from 00e3f8e0
pub fn hkx_attribute_hkx_attribute(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(STRING_PTR_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr() + 4, 0);
    this
}
