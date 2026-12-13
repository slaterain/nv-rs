use engine_core::prelude::*;
const BASE_CONSTRUCTOR: u32 = 0x00cb_fba0;
// Typed from 00e468b0
pub fn constructor_stores_the_vtables_and_the_empty_array(e: &mut Engine, this: Ptr) -> u32 {
    let this = this.addr();
    e.call(BASE_CONSTRUCTOR, &args![this]);
    e.mem.set_u32(this.wrapping_add(0x30), 0x0102_f13c);
    e.mem.set_u32(this, 0x010e_7700);
    e.mem.set_u32(this.wrapping_add(8), 0x010e_76f4);
    e.mem.set_u32(this.wrapping_add(0xc), 0x010e_76e0);
    e.mem.set_u32(this.wrapping_add(0x10), 0x010e_76d4);
    e.mem.set_u32(this.wrapping_add(0x14), 0x010e_76c8);
    e.mem.set_u32(this.wrapping_add(0x30), 0x010e_76ac);
    e.mem.set_u32(this.wrapping_add(0x34), 0);
    e.mem.set_u32(this.wrapping_add(0x38), 0);
    e.mem.set_u32(this.wrapping_add(0x3c), 0x8000_0000);
    this
}
