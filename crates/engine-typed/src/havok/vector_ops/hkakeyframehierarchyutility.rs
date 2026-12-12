use engine_core::prelude::*;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
// Typed from 00d6b4b0
pub fn hka_key_frame_hierarchy_utility_initialize(e: &mut Engine, list: Ptr, out: Ptr) {
    let list = list.addr();
    let mut element = out.addr();
    let mut i = 0u32;
    while (i as i32) < (e.mem.u32(list) as i32) {
        let object = e
            .mem
            .u32(e.mem.u32(list + 4).wrapping_add(i.wrapping_mul(4)));
        for (from, to) in [(0x140, 0), (0x160, 0x10), (0x1b0, 0x20), (0x1c0, 0x30)] {
            copy_vec(e, object.wrapping_add(from), element.wrapping_add(to));
        }
        i += 1;
        element = element.wrapping_add(0x40);
    }
}
