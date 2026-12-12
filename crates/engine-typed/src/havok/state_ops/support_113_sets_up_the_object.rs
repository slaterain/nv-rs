use engine_core::prelude::*;

// Typed from 00e347c0
pub fn sets_up_the_object(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u16(base + 6, 1);
    e.mem.set_u32(base, 0x010e_b770);
    e.mem.set_u32(base + 8, 0);
    e.call(0x00cb_0a60, &args![base + 0xc]);
    e.mem.set_u32(base + 0x10, 0);
    e.mem.set_u32(base + 0x14, 0);
    e.mem.set_u32(base + 0x18, 0);
    e.mem.set_u32(base + 0x1c, 0x8000_0000);
    e.mem.set_u32(base + 0x20, 0);
    e.mem.set_u32(base + 0x24, 0);
    e.mem.set_u32(base + 0x28, 0x8000_0000);
    this
}
