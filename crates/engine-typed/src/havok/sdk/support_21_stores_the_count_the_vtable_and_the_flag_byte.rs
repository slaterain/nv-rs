use engine_core::prelude::*;
const VTABLE: u32 = 0x010c_b3f0;
// Typed from 00cd47e0
pub fn stores_the_count_the_vtable_and_the_flag_byte(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u16(this + 6, 1);
    e.mem.set_u32(this, VTABLE);
    e.mem.set_u8(this + 8, 1);
    this
}
