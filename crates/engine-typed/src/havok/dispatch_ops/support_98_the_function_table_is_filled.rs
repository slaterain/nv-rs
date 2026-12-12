use engine_core::prelude::*;

// Typed from 00da6fd0
pub fn the_function_table_is_filled(e: &mut Engine, table: u32) {
    e.mem.set_u32(table, 0x00da_6fa0);
    e.mem.set_u32(table + 0x2c, 0x00da_6eb0);
    e.mem.set_u32(table + 0x28, 0);
    for offset in [0x8, 0xc, 0x10, 0x14] {
        e.mem.set_u32(table + offset, 0);
    }
    e.mem.set_u32(table + 0x18, 0x00da_6e60);
    e.mem.set_u32(table + 0x1c, 0x00da_6de0);
    e.mem.set_u32(table + 0x20, 0x00da_6e10);
    e.mem.set_u32(table + 0x24, 0x00da_6e30);
    e.mem.set_u32(table + 4, 0x00da_6dc0);
    e.mem.set_u8(table + 0x30, 1);
}
