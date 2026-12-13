use engine_core::prelude::*;

// Typed from 00d408e0
pub fn fills_the_record(e: &mut Engine, record: Ptr) {
    let r = record.addr();
    e.mem.set_u32(r, 0x00d4_01d0);
    e.mem.set_u32(r + 4, 0x00d4_06c0);
    e.mem.set_u32(r + 8, 0x00da_c450);
    e.mem.set_u32(r + 0xc, 0x00da_f8e0);
    e.mem.set_u8(r + 0x10, 0);
    e.mem.set_u8(r + 0x11, 0);
}
