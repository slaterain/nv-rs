use engine_core::prelude::*;
const COUNT: u32 = 0x21;
// Typed from 00db09b0
pub fn hkp_box_box_manifold_find_in_manifold(
    e: &mut Engine,
    this: Ptr,
    found: Ptr,
    key: Ptr,
) -> Ptr {
    let manifold = this.addr();
    let mut index = i32::from(e.mem.u8(manifold + COUNT)) - 1;
    while index >= 0 {
        let entry = manifold.wrapping_add((index as u32).wrapping_mul(4));
        if e.mem.u8(entry) == e.mem.u8(key.addr())
            && e.mem.u8(entry + 1) == e.mem.u8(key.addr() + 1)
        {
            e.mem.set_u8(found.addr(), 1);
            return found;
        }
        index -= 1;
    }
    e.mem.set_u8(found.addr(), 0);
    found
}
