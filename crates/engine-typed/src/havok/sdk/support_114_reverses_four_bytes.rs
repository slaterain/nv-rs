use engine_core::prelude::*;
fn swap_byte_pair(e: &mut Engine, base: u32, first: u32, second: u32) {
    let low = e.mem.u8(base.wrapping_add(first));
    let high = e.mem.u8(base.wrapping_add(second));
    e.mem.set_u8(base.wrapping_add(first), high);
    e.mem.set_u8(base.wrapping_add(second), low);
}
// Typed from 00e52fe0
pub fn reverses_four_bytes(e: &mut Engine, bytes: Ptr) {
    let base = bytes.addr();
    swap_byte_pair(e, base, 0, 3);
    swap_byte_pair(e, base, 1, 2);
}

// Typed from 00e53000
pub fn swaps_three_16_bit_words(e: &mut Engine, bytes: Ptr) {
    let base = bytes.addr();
    swap_byte_pair(e, base, 0, 1);
    swap_byte_pair(e, base, 2, 3);
    swap_byte_pair(e, base, 4, 5);
}

// Typed from 00e53030
pub fn reverses_three_32_bit_words(e: &mut Engine, bytes: Ptr) {
    let base = bytes.addr();
    swap_byte_pair(e, base, 0, 3);
    swap_byte_pair(e, base, 1, 2);
    swap_byte_pair(e, base, 4, 7);
    swap_byte_pair(e, base, 5, 6);
    swap_byte_pair(e, base, 8, 0xb);
    swap_byte_pair(e, base, 9, 0xa);
}
