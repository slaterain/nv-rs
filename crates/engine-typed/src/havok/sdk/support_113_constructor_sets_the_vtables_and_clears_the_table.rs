use engine_core::prelude::*;
const BASE_CONSTRUCTOR: u32 = 0x00cb_fba0;
// Typed from 00e45530
pub fn constructor_sets_the_vtables_and_clears_the_table(e: &mut Engine, this: Ptr) -> u32 {
    let this = this.addr();
    e.call(BASE_CONSTRUCTOR, &args![this]);
    e.mem.set_u32(this, 0x010e_6dec);
    e.mem.set_u32(this.wrapping_add(8), 0x010e_6de0);
    e.mem.set_u32(this.wrapping_add(0xc), 0x010e_6dcc);
    e.mem.set_u32(this.wrapping_add(0x10), 0x010e_6dc0);
    e.mem.set_u32(this.wrapping_add(0x14), 0x010e_6db4);
    e.mem.set_u8(this.wrapping_add(0x30), 1);
    for word in 0..32u32 {
        e.mem.set_u32(this.wrapping_add(0x34 + 4 * word), 0);
    }
    this
}
