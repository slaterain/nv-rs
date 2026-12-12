use engine_core::prelude::*;

// Typed from 00c74870
pub fn float_store_quiets_a_signalling_nan(e: &mut Engine, this: u32, index: u32, value: f32) {
    let slot = this
        .wrapping_add(index.wrapping_mul(48))
        .wrapping_add(0x1b4);
    e.mem.set_u32(slot, x87_quiet_bits(value.to_bits()));
}

// Typed from 00c748d0
pub fn pair_store_writes_both_floats(
    e: &mut Engine,
    this: u32,
    index: u32,
    first: f32,
    second: f32,
) {
    let base = this.wrapping_add(index.wrapping_mul(80));
    e.mem
        .set_u32(base.wrapping_add(0x134), x87_quiet_bits(first.to_bits()));
    e.mem
        .set_u32(base.wrapping_add(0x138), x87_quiet_bits(second.to_bits()));
}
