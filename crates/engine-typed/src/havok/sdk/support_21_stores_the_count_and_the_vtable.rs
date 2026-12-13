use engine_core::prelude::*;
const VTABLE: u32 = 0x010c_b398;
// Typed from 00cd4260
pub fn stores_the_count_and_the_vtable(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u16(this + 6, 1);
    e.mem.set_u32(this, VTABLE);
    this
}
