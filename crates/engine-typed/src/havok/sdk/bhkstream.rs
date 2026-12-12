use engine_core::prelude::*;
const SWAP_WORDS: u32 = 0x00a6_2150;
// Typed from 00cf0930
pub fn bhk_stream_swap_hk_array(e: &mut Engine, data: u32, byte_count: i32, array: Ptr) {
    let n = byte_count.wrapping_add((byte_count >> 31) & 3) >> 2;
    e.call(SWAP_WORDS, &args![data, n]);
    let size = e.mem.u32(array.addr() + 4);
    let capacity = e.mem.u32(array.addr() + 8);
    let first = e.mem.u32(array.addr());
    e.call(SWAP_WORDS, &args![data, n]);
    e.mem.set_u32(array.addr(), first);
    e.mem.set_u32(array.addr() + 4, size);
    e.mem.set_u32(array.addr() + 8, capacity);
}
