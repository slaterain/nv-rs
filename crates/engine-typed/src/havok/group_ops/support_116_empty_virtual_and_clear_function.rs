use engine_core::prelude::*;

// Typed from 00e46e80
pub fn empty_virtual_and_clear_function(e: &mut Engine, this: Ptr) -> u32 {
    let this = this.addr();
    for word in 0..5u32 {
        e.mem.set_u32(this.wrapping_add(4 * word), 0);
    }
    this
}
