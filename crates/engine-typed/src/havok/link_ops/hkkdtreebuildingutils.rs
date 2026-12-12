use engine_core::prelude::*;
fn move_node(e: &mut Engine, base: u32, destination: u32, source: u32) {
    let word = e.mem.u32(source);
    let target = base.wrapping_add(destination);
    if (word as i32) >= 0 {
        e.mem.set_u32(target, word);
        let second = e.mem.u32(source.wrapping_add(4));
        e.mem.set_u32(target + 4, second);
    } else {
        e.mem.set_u32(target, word);
        let second = e.mem.u32(source.wrapping_add(4));
        e.mem.set_u32(target + 4, second);
        let offset = (word & 0x7fff_fffc)
            .wrapping_add(source)
            .wrapping_sub(base)
            .wrapping_sub(destination);
        let relative = (((offset as i32) >> 3) as u32).wrapping_mul(8);
        e.mem.set_u32(target, relative | (word & 0x8000_0003));
    }
}
// Typed from 00d9d950
pub fn hk_kd_tree_building_utils_complete_distributed_build(
    e: &mut Engine,
    tree: Ptr,
    count: i32,
    bounds: Ptr,
    offsets: Ptr,
) {
    if count >= 8 {
        let base = e.mem.u32(tree.addr());
        move_node(e, base, 0x20, base.wrapping_add(0x40));
        let mut slot = e.mem.u32(offsets.addr()).wrapping_add(8);
        move_node(e, base, 0x28, base.wrapping_add(slot.wrapping_mul(8)));
        slot = slot.wrapping_add(e.mem.u32(offsets.addr() + 4));
        move_node(e, base, 0x30, base.wrapping_add(slot.wrapping_mul(8)));
        slot = slot.wrapping_add(e.mem.u32(offsets.addr() + 8));
        move_node(e, base, 0x38, base.wrapping_add(slot.wrapping_mul(8)));
    }
    if bounds.addr() != 0 {
        let b = bounds.addr();
        let mut high = e.mem.i32(b + 8);
        if high <= e.mem.i32(b + 0xc) {
            high = e.mem.i32(b + 0xc);
        }
        let mut low = e.mem.i32(b);
        if low <= e.mem.i32(b + 4) {
            low = e.mem.i32(b + 4);
        }
        if low <= high {
            low = high;
        }
        e.mem.set_i32(tree.addr() + 0xc, low);
    }
}
