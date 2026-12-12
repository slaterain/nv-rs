use engine_core::prelude::*;

// Typed from 00d1fa20
pub fn fills_the_array_with_ones_and_clears_the_flag(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(base + 0x1c) {
        let data = e.mem.u32(base + 0x18);
        e.mem.set_u32(data.wrapping_add(index.wrapping_mul(4)), 1);
        index = index.wrapping_add(1);
    }
    e.mem.set_u8(base + 0x24, 0);
}
