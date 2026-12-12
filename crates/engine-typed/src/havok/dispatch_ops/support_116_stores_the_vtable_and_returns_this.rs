use engine_core::prelude::*;

// Typed from 00e4ae80
pub fn stores_the_vtable_and_returns_this(e: &mut Engine, this: Ptr, _unused_1: u32) -> u32 {
    let this = this.addr();
    e.mem.set_u32(this, 0x010e_c1ec);
    this
}
