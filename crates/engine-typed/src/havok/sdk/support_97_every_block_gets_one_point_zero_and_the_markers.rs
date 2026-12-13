use engine_core::prelude::*;

// Typed from 00d98390
pub fn every_block_gets_one_point_zero_and_the_markers(e: &mut Engine, this: Ptr) -> Ptr {
    let array = this.addr();
    for block in 0..4u32 {
        let base = array.wrapping_add(0x50 * block);
        e.mem.set_f32(base + 0x10, 1.0);
        e.mem.set_u32(base + 0x14, 0xffff_ffff);
        e.mem.set_u32(base + 0x40, 0);
        e.mem.set_u32(base + 0x20, 0xffff_ffff);
    }
    this
}
