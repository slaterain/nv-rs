use engine_core::prelude::*;
const CALC_CONTENT_STATISTICS: u32 = 0x00d2_13e0;
fn high_mask(shift: u32) -> u32 {
    1u32.wrapping_shl(0x20u32.wrapping_sub(shift))
        .wrapping_sub(1)
}
// Typed from 00e3c9c0
pub fn collection_statistics_tail_call_replaces_the_second_word(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    _unused_2: u32,
) {
    e.call(CALC_CONTENT_STATISTICS, &args![this, first, 0x0126_9198u32]);
}

// Typed from 00e3cad0
pub fn mask_function_follows_the_counts(e: &mut Engine, this: Ptr) -> u32 {
    let this = this.addr();
    if e.mem.u32(this.wrapping_add(0x60)) != 0 {
        return 0;
    }
    let shift = e.mem.u32(this.wrapping_add(0xc));
    if e.mem.u32(this.wrapping_add(0x6c)) != 0 {
        return 1u32.wrapping_shl(shift);
    }
    if e.mem.u32(this.wrapping_add(0x78)) != 0 {
        let mask = high_mask(shift);
        return mask.wrapping_shl(shift);
    }
    u32::MAX
}
