use super::{load_vec_wrapping as load_vec, store_vec_wrapping as store_vec};
use engine_core::prelude::*;

// Typed from 00d9a4e0
pub fn the_record_copy_moves_two_vectors_a_word_and_two_halves(
    e: &mut Engine,
    this: Ptr,
    source: u32,
) -> Ptr {
    let this_address = this.addr();
    for offset in [0u32, 0x10] {
        let vector = load_vec(e, source.wrapping_add(offset));
        store_vec(e, this_address.wrapping_add(offset), vector);
    }
    for _ in 0..2 {
        let word = e.mem.u32(source.wrapping_add(0x20));
        e.mem.set_u32(this_address.wrapping_add(0x20), word);
    }
    let half = e.mem.u16(source.wrapping_add(0x24));
    e.mem.set_u16(this_address.wrapping_add(0x24), half);
    let half = e.mem.u16(source.wrapping_add(0x26));
    e.mem.set_u16(this_address.wrapping_add(0x26), half);
    this
}
