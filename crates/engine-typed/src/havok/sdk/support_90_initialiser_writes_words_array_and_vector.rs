use engine_core::prelude::*;

// Typed from 00ce14b0
pub fn initialiser_writes_words_array_and_vector(
    e: &mut Engine,
    this: Ptr,
    first: u16,
    second: u16,
    third: u16,
    vector: Ptr,
) -> Ptr {
    let base = this.addr();
    e.mem.set_u16(base + 0x20, first);
    e.mem.set_u16(base + 0x22, second);
    e.mem.set_u32(base, 0);
    e.mem.set_u32(base + 4, 0);
    e.mem.set_u32(base + 8, 0x8000_0000);
    e.mem.set_u16(base + 0x24, third);
    for lane in 0..4 {
        let word = e.mem.u32(vector.addr() + 4 * lane);
        e.mem.set_u32(base + 0x10 + 4 * lane, word);
    }
    this
}
