use engine_core::prelude::*;
const DEFAULT_VALUE: u32 = 0x0101_3970;
const VTABLE: u32 = 0x010c_b36c;
// Typed from 00cd3f90
pub fn stores_the_default_value_the_count_and_the_vtable(e: &mut Engine, this: u32) -> u32 {
    let value = x87_quiet_bits(e.mem.u32(DEFAULT_VALUE));
    e.mem.set_u32(this + 8, value);
    e.mem.set_u16(this + 6, 1);
    e.mem.set_u32(this, VTABLE);
    this
}
