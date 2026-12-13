use engine_core::prelude::*;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const BASE_CONSTRUCTOR: u32 = 0x00cb_fba0;
// Typed from 00e46b30
pub fn object_gets_a_reference(e: &mut Engine, this: Ptr, object: u32) -> u32 {
    let this = this.addr();
    e.call(BASE_CONSTRUCTOR, &args![this]);
    e.mem.set_u32(this.wrapping_add(0x30), 0x010c_b1e4);
    e.mem.set_u32(this, 0x010e_7874);
    e.mem.set_u32(this.wrapping_add(8), 0x010e_7868);
    e.mem.set_u32(this.wrapping_add(0xc), 0x010e_7854);
    e.mem.set_u32(this.wrapping_add(0x10), 0x010e_7848);
    e.mem.set_u32(this.wrapping_add(0x14), 0x010e_783c);
    e.mem.set_u32(this.wrapping_add(0x30), 0x010e_781c);
    e.mem.set_u32(this.wrapping_add(0x34), object);
    if object != 0 {
        e.call(ADD_REFERENCE, &args![object]);
    }
    this
}
