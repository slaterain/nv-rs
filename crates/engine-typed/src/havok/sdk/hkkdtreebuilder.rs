use engine_core::prelude::*;
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
// Typed from 00df3120
pub fn a_vector_is_stored_in_a_slot(e: &mut Engine, array: u32, index: u32, vector: u32) {
    let slot = array.wrapping_add(index << 4);
    copy_vector(e, vector, slot);
}
