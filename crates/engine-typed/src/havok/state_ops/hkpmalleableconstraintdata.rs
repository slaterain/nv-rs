use engine_core::prelude::*;

// Typed from 00cdf690
pub fn hkp_malleable_constraint_data_is_valid(e: &mut Engine, this: Ptr, word: u32) -> u32 {
    let wrapped = e.mem.u32(this.addr() + 0xc);
    e.vcall(wrapped, 0x1c, &args![word]);
    word
}
