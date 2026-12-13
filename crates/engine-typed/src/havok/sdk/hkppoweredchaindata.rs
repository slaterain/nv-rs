use engine_core::prelude::*;
const ATOM_INIT: u32 = 0x00d2_1ce0;
const DEFAULT_DAMPING: u32 = 0x010d_0c80;
const DEFAULT_MAX_ERROR: u32 = 0x0101_e2bc;
const DEFAULT_TAU: u32 = 0x0101_8180;
const DONT_DEALLOCATE: u32 = 0x8000_0000;
const POWERED_CHAIN_VTABLE: u32 = 0x010e_b9d4;
fn copy_float(e: &mut Engine, from: u32, to: u32) {
    let value = x87_quiet(e.mem.f32(from));
    e.mem.set_f32(to, value);
}
// Typed from 00e3b8f0
pub fn powered_chain_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let data = this.addr();
    e.mem.set_u16(data + 6, 1);
    e.mem.set_u32(data + 8, 0);
    e.mem.set_u32(data, POWERED_CHAIN_VTABLE);
    e.mem.set_u16(data + 0xc, 1);
    e.mem.set_u32(data + 0x18, 0);
    e.mem.set_u32(data + 0x1c, 0);
    e.mem.set_u32(data + 0x20, DONT_DEALLOCATE);
    copy_float(e, DEFAULT_TAU, data + 0x24);
    e.mem.set_f32(data + 0x28, 1.0);
    copy_float(e, DEFAULT_DAMPING, data + 0x2c);
    copy_float(e, DEFAULT_DAMPING, data + 0x34);
    e.mem.set_f32(data + 0x30, 1.0);
    e.mem.set_f32(data + 0x38, 1.0);
    copy_float(e, DEFAULT_MAX_ERROR, data + 0x3c);
    e.call(ATOM_INIT, &args![data + 0xc, data]);
    this
}
