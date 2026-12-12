use engine_core::prelude::*;
const STRING_CONSTRUCTOR: u32 = 0x00cb_0a60;
// Typed from 00e4af60
pub fn plain_constructor_builds_the_empty_string(e: &mut Engine, this: Ptr) -> u32 {
    let this = this.addr();
    e.mem.set_u16(this.wrapping_add(6), 1);
    e.mem.set_u32(this, 0x010e_c1fc);
    e.call(STRING_CONSTRUCTOR, &args![this.wrapping_add(0x14)]);
    this
}
