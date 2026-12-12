use engine_core::prelude::*;
const COUNT: u32 = 0x21;
const FLAG: u32 = 0x22;
// Typed from 00db0900
pub fn hkp_box_box_manifold_remove_point(e: &mut Engine, this: Ptr, index: u32) {
    let manifold = this.addr();
    e.mem.set_u8(manifold + FLAG, 0);
    let count = u32::from(e.mem.u8(manifold + COUNT));
    let last = e
        .mem
        .u32(manifold.wrapping_add(count.wrapping_mul(4)).wrapping_sub(4));
    e.mem
        .set_u32(manifold.wrapping_add(index.wrapping_mul(4)), last);
    let count = e.mem.u8(manifold + COUNT).wrapping_sub(1);
    e.mem.set_u8(manifold + COUNT, count);
}

// Typed from 00db0920
pub fn clear_zeroes_the_listed_fields_and_returns_this(e: &mut Engine, this: Ptr) -> Ptr {
    let manifold = this.addr();
    for offset in [2, 0xa, 0x12, 0x1a, 6, 0xe, 0x16, 0x1e] {
        e.mem.set_u16(manifold + offset, 0);
    }
    e.mem.set_u8(manifold + COUNT, 0);
    e.mem.set_u8(manifold + 0x20, 0);
    e.mem.set_u8(manifold + FLAG, 0);
    this
}
