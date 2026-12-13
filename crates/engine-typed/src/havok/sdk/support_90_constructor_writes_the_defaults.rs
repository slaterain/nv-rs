use engine_core::prelude::*;
const OBJECT_VTABLE: u32 = 0x010c_b798;
fn copy_float(e: &mut Engine, source: u32, destination: u32) {
    let bits = x87_quiet_bits(e.mem.u32(source));
    e.mem.set_u32(destination, bits);
}
// Typed from 00cdf560
pub fn constructor_writes_the_defaults(e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u16(base + 6, 1);
    e.mem.set_u8(base + 8, 0);
    copy_float(e, 0x010c_b790, base + 0xc);
    e.mem.set_u32(base, OBJECT_VTABLE);
    copy_float(e, 0x0108_cb00, base + 0x10);
    e.mem.set_u8(base + 8, 1);
    copy_float(e, 0x0103_0ff0, base + 0x14);
    e.mem.set_u32(base + 0x18, 0x3f80_0000);
    e.mem.set_u32(base + 0x20, 0x3f80_0000);
    copy_float(e, 0x0101_62c0, base + 0x1c);
    this
}
