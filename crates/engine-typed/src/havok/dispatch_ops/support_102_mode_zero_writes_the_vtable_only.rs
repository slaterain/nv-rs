use engine_core::prelude::*;

// Typed from 00dfb2d0
pub fn mode_zero_writes_the_vtable_only(e: &mut Engine, this: Ptr, mode: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, 0x0103_05a8);
    if mode != 0 {
        e.mem.set_u32(base + 0xc, 0);
    }
    e.mem.set_u32(base, 0x010c_e3c8);
    if mode != 0 {
        e.mem.set_u32(base + 0xc, 8);
        e.mem.set_u8(base + 0x10, 2);
    }
    e.mem.set_u32(base, 0x010d_0d70);
    if mode != 0 {
        e.mem.set_u8(base + 0x10, 0);
    }
    e.mem.set_u32(base, 0x010d_0dac);
    e.mem.set_u32(base + 0x30, 0x010c_6fd0);
    if mode == 1 {
        let source = e.mem.u32(base + 0x14);
        e.mem.set_u32(base + 0xc, 0xa);
        for lane in 0..4 {
            let word = e.mem.u32(source + 0x10 + 4 * lane);
            e.mem.set_u32(base + 0x20 + 4 * lane, word);
        }
        let low = e.mem.u32(source + 0x20);
        e.mem.set_u32(base + 0x18, low);
        let high = e.mem.u32(source + 0x24);
        e.mem.set_u32(base + 0x1c, high);
    }
    this
}
