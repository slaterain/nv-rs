use engine_core::prelude::*;
fn swap_bytes(e: &mut Engine, base: u32, first: i32, second: i32) {
    let first = first as u32;
    let second = second as u32;
    let held = e.mem.u8(base.wrapping_add(first));
    let other = e.mem.u8(base.wrapping_add(second));
    e.mem.set_u8(base.wrapping_add(first), other);
    e.mem.set_u8(base.wrapping_add(second), held);
}
// Typed from 00e06010
pub fn the_counted_block_swaps_records_then_trailing_words(e: &mut Engine, block: Ptr) {
    let block = block.addr();
    if e.mem.u8(block + 2) != 0 {
        let mut index: i32 = 0;
        let mut at = block + 6;
        loop {
            swap_bytes(e, at, 0, 1);
            index += 1;
            at = at.wrapping_add(8);
            if index >= i32::from(e.mem.u8(block + 2)) {
                break;
            }
        }
    }
    let words = i32::from(e.mem.u8(block + 1)) + i32::from(e.mem.u8(block));
    let start = block + u32::from(e.mem.u8(block + 2)) * 8 + 4;
    if words > 0 {
        let mut index: i32 = 0;
        loop {
            swap_bytes(e, start, index * 2, index * 2 + 1);
            index += 1;
            if index >= words {
                break;
            }
        }
    }
}
