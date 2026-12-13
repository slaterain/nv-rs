use engine_core::prelude::*;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00e49040
pub fn bit_test_answers_its_out_pointer(
    e: &mut Engine,
    _this: Ptr,
    out: u32,
    bits: u32,
    index: u32,
) -> u32 {
    let word_index = e.mem.u32(bits).wrapping_add(index / 31);
    let bit = index % 31;
    let word = e.mem.u32(
        bits.wrapping_add(word_index.wrapping_mul(4))
            .wrapping_add(4),
    );
    e.mem.set_u8(out, u8::from(word & (1 << bit) != 0));
    out
}

// Typed from 00e490d0
pub fn destructor_drops_both_references_in_order(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    let first = e.mem.u32(this.wrapping_add(0x1c));
    e.mem.set_u32(this, 0x010e_8e94);
    e.mem.set_u32(this.wrapping_add(0x10), 0x010e_8e74);
    e.call(REMOVE_REFERENCE, &args![first]);
    let second = e.mem.u32(this.wrapping_add(0x18));
    e.call(REMOVE_REFERENCE, &args![second]);
    e.mem.set_u32(this.wrapping_add(0x10), 0x010c_6fb0);
    e.mem.set_u32(this, 0x0102_e388);
}
