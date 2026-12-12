use engine_core::prelude::*;
const GENERIC_CINFO_BLOCK_VTABLE: u32 = 0x010c_9f38;

// Typed from 00cc7f10
pub fn block_initialiser_sets_the_generic_cinfo_block(e: &mut Engine, this: Ptr) -> Ptr {
    let block = this.addr();
    e.mem.set_u32(block + 4, 0);
    e.mem.set_u32(block + 8, 1);
    e.mem.set_u32(block + 0xc, 0);
    e.mem.set_u32(block + 0x10, 0);
    e.mem.set_u32(block, GENERIC_CINFO_BLOCK_VTABLE);
    this
}
