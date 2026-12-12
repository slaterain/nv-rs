use engine_core::prelude::*;

// Typed from 00d49c40
pub fn writes_the_vtable_word(e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    e.mem.set_u32(this.addr(), 0x010c_fd10);
    this
}
