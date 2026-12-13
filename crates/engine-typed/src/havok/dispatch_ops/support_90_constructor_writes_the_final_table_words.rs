use engine_core::prelude::*;

// Typed from 00cbfba0
pub fn constructor_writes_the_final_table_words(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u16(base + 6, 1);
    e.mem.set_u32(base + 8, 0x010c_3b80);
    e.mem.set_u32(base + 0xc, 0x010c_3b98);
    e.mem.set_u32(base + 0x10, 0x010c_3bac);
    e.mem.set_u32(base + 0x14, 0x010c_3b8c);
    e.mem.set_u32(base, 0x010c_92d4);
    e.mem.set_u32(base + 8, 0x010c_92c8);
    e.mem.set_u32(base + 0xc, 0x010c_92b4);
    e.mem.set_u32(base + 0x10, 0x010c_92a8);
    e.mem.set_u32(base + 0x14, 0x010c_929c);
    e.mem.set_u32(base + 0x20, 0);
    this
}
