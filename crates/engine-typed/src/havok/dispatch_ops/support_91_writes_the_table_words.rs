use engine_core::prelude::*;

// Typed from 00cfa860
pub fn writes_the_table_words(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base + 0x14, 0x010c_3b8c);
    e.mem.set_u32(base + 0x10, 0x010c_3bac);
    e.mem.set_u32(base + 0xc, 0x010c_3b98);
    e.mem.set_u32(base + 8, 0x010c_3b80);
    e.mem.set_u32(base, 0x0102_e388);
}
