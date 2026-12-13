use engine_core::prelude::*;

// Typed from 00d400f0
pub fn fills_the_record(e: &mut Engine, record: Ptr) {
    let r = record.addr();
    e.mem.set_u32(r, 0x00d3_fdf0);
    e.mem.set_u32(r + 0x2c, 0x00d3_fe90);
    e.mem.set_u32(r + 0x28, 0);
    e.mem.set_u32(r + 8, 0x00d3_fe10);
    e.mem.set_u32(r + 0xc, 0x00d3_fd60);
    e.mem.set_u32(r + 0x10, 0x00d3_fda0);
    e.mem.set_u32(r + 0x14, 0x00d3_fde0);
    e.mem.set_u32(r + 0x18, 0);
    e.mem.set_u32(r + 4, 0x00d3_fe70);
    e.mem.set_u8(r + 0x30, 0);
}
