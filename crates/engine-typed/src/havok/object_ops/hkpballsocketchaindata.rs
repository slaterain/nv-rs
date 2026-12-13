use engine_core::prelude::*;
const ATOM_INIT: u32 = 0x00d2_1ce0;
const CHAIN_DATA_VTABLE: u32 = 0x010d_0c8c;
const SETTING_A: u32 = 0x0101_8180;
const SETTING_C: u32 = 0x010d_0c80;
const SETTING_D: u32 = 0x0101_e2bc;
// Typed from 00d53d90
pub fn hkp_ball_socket_chain_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let object = this.addr();
    let setting_a = x87_quiet_bits(e.mem.u32(SETTING_A));
    e.mem.set_u16(object + 6, 1);
    e.mem.set_u32(object + 8, 0);
    e.mem.set_u32(object, CHAIN_DATA_VTABLE);
    e.mem.set_u16(object + 0xc, 1);
    e.mem.set_u32(object + 0x18, 0);
    e.mem.set_u32(object + 0x1c, 0);
    e.mem.set_u32(object + 0x20, 0x8000_0000);
    e.mem.set_u32(object + 0x24, setting_a);
    e.mem.set_f32(object + 0x28, 1.0);
    let setting_c = x87_quiet_bits(e.mem.u32(SETTING_C));
    e.mem.set_u32(object + 0x2c, setting_c);
    let setting_d = x87_quiet_bits(e.mem.u32(SETTING_D));
    e.mem.set_u32(object + 0x30, setting_d);
    e.call(ATOM_INIT, &args![object + 0xc, object]);
    this
}
