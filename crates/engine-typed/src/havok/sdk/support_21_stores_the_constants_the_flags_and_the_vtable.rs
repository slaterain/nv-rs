use engine_core::prelude::*;
const VALUE_AT_0C: u32 = 0x010c_b790;
const VALUE_AT_10: u32 = 0x0108_cb00;
const VALUE_AT_14: u32 = 0x0103_0ff0;
const VTABLE: u32 = 0x010c_c0ec;
// Typed from 00cf43b0
pub fn stores_the_constants_the_flags_and_the_vtable(e: &mut Engine, this: u32) -> u32 {
    let first = x87_quiet_bits(e.mem.u32(VALUE_AT_0C));
    e.mem.set_u32(this + 0xc, first);
    e.mem.set_u16(this + 6, 1);
    let second = x87_quiet_bits(e.mem.u32(VALUE_AT_10));
    e.mem.set_u32(this + 0x10, second);
    e.mem.set_u8(this + 8, 2);
    e.mem.set_f32(this + 0x18, 1.0);
    let third = x87_quiet_bits(e.mem.u32(VALUE_AT_14));
    e.mem.set_u32(this + 0x14, third);
    e.mem.set_u8(this + 0x1c, 0);
    e.mem.set_u32(this, VTABLE);
    this
}
