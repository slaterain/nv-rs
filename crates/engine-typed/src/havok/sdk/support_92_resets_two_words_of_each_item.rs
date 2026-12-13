use engine_core::prelude::*;

// Typed from 00d1a300
pub fn resets_two_words_of_each_item(e: &mut Engine, items: Ptr, count: i32) {
    for index in 0..count.max(0) as u32 {
        let item = e.mem.u32(items.addr().wrapping_add(index.wrapping_mul(4)));
        e.mem.set_u32(item.wrapping_add(0x30), 1);
        e.mem.set_u32(item.wrapping_add(0x40), 0);
    }
}
