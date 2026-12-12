use engine_core::prelude::*;
const CINFO_VTABLE: u32 = 0x010c_5dc0;
// Typed from 00c88430
pub fn the_constraint_info_starts_with_one_in_its_second_word(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u32(this + 4, 0);
    e.mem.set_u32(this + 8, 1);
    e.mem.set_u32(this + 0xc, 0);
    e.mem.set_u32(this + 0x10, 0);
    e.mem.set_u32(this, CINFO_VTABLE);
    this
}
