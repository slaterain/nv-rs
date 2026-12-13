use engine_core::prelude::*;
const COUNT_CHILD_SHAPES: u32 = 0x00d1_f1e0;
// Typed from 00d554a0
pub fn the_count_is_computed_once_and_cached(e: &mut Engine, this: Ptr) -> i32 {
    if e.mem.i32(this.addr() + 0xd0) < 0 {
        let count = e.call(COUNT_CHILD_SHAPES, &args![this]).i32();
        e.mem.set_i32(this.addr() + 0xd0, count);
    }
    e.mem.i32(this.addr() + 0xd0)
}

// Typed from 00d554c0
pub fn copies_the_vector(e: &mut Engine, this: Ptr, source: Ptr) {
    for lane in 0..4 {
        let bits = e.mem.u32(source.addr() + lane * 4);
        e.mem.set_u32(this.addr() + 0x80 + lane * 4, bits);
    }
}
