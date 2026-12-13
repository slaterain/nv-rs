use engine_core::prelude::*;

// Typed from 00d41ec0
pub fn fills_the_record(e: &mut Engine, record: Ptr) {
    let r = record.addr();
    e.mem.set_u32(r, 0x00d4_18d0);
    e.mem.set_u32(r + 0x2c, 0x00d4_1a30);
    e.mem.set_u32(r + 0x28, 0x00d4_1930);
    e.mem.set_u32(r + 8, 0x00d4_1860);
    e.mem.set_u32(r + 0xc, 0x00d4_17b0);
    e.mem.set_u32(r + 0x10, 0x00d4_17f0);
    e.mem.set_u32(r + 0x14, 0x00d4_1830);
    e.mem.set_u32(r + 4, 0x00d4_18b0);
    e.mem.set_u8(r + 0x30, 1);
}
