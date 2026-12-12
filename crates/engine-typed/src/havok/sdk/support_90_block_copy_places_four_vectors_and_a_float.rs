use engine_core::prelude::*;
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
const QUATERNION_SET: u32 = 0x00cb_26e0;
// Typed from 00cf5f80
pub fn block_copy_places_four_vectors_and_a_float(e: &mut Engine, this: Ptr, source: Ptr) {
    let (base, from) = (this.addr(), source.addr());
    let bits = x87_quiet_bits(e.mem.u32(from + 4));
    e.mem.set_u32(base + 0x90, bits);
    copy_vector(e, from + 0x20, base + 0x50);
    copy_vector(e, from + 0x30, base + 0x60);
    copy_vector(e, from + 0x40, base + 0x70);
    copy_vector(e, from + 0x10, base + 0x80);
}

// Typed from 00cf5fc0
pub fn vector_copy_and_quaternion_set(e: &mut Engine, this: Ptr, source: Ptr) {
    copy_vector(e, source.addr() + 0x30, this.addr() + 0x10);
    e.call(QUATERNION_SET, &args![this.addr() + 0x20, source]);
}
