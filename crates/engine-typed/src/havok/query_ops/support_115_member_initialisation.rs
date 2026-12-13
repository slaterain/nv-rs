use engine_core::prelude::*;

// Typed from 00e607c0
pub fn member_initialisation(e: &mut Engine, this: Ptr, value: f32) -> Ptr {
    let base = this.addr();
    e.mem
        .set_u32(base.wrapping_add(0x10), x87_quiet_bits(value.to_bits()));
    e.mem.set_u16(base.wrapping_add(6), 1);
    e.mem.set_u32(base.wrapping_add(8), 0);
    e.mem.set_u32(base.wrapping_add(0xc), 0x14);
    e.mem.set_u32(base.wrapping_add(0x14), 0x010c_6fb0);
    e.mem.set_u32(base, 0x010e_ce2c);
    e.mem.set_u32(base.wrapping_add(0x14), 0x010e_ce08);
    this
}
