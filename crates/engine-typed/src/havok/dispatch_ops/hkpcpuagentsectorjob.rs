use engine_core::prelude::*;

// Typed from 00d93310
pub fn sets_the_three_words(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    e.mem.set_u32(me, 0x10);
    e.mem.set_u32(me + 4, 0);
    e.mem.set_u32(me + 8, 0x100);
    this
}
