use engine_core::prelude::*;
const FIRST_FLOAT: u32 = 0x010c_b790;
const SECOND_FLOAT: u32 = 0x0108_cb00;
const VTABLE: u32 = 0x010d_3838;
// Typed from 00d86220
pub fn constructor_fills_the_record_and_quiets_the_float_constants(
    e: &mut Engine,
    this: Ptr,
) -> Ptr {
    let this = this.addr();
    let first = x87_quiet_bits(e.mem.u32(FIRST_FLOAT));
    e.mem.set_u16(this + 6, 1);
    e.mem.set_u8(this + 8, 0);
    e.mem.set_u32(this + 0xc, first);
    let second = x87_quiet_bits(e.mem.u32(SECOND_FLOAT));
    e.mem.set_u32(this, VTABLE);
    e.mem.set_u32(this + 0x10, second);
    e.mem.set_u8(this + 8, 3);
    e.mem.set_f32(this + 0x14, 0.0);
    e.mem.set_f32(this + 0x18, 0.0);
    Ptr::new(this)
}
