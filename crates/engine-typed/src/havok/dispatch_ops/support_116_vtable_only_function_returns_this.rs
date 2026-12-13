use engine_core::prelude::*;

// Typed from 00e4ad00
pub fn vtable_only_function_returns_this(e: &mut Engine, this: Ptr, _unused_1: u32) -> u32 {
    let this = this.addr();
    e.mem.set_u32(this, 0x010e_c1dc);
    this
}
