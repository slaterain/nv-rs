use engine_core::prelude::*;
const CACHE: u32 = 0xc;
const CACHE_CLEANUP: u32 = 0x00da_d640;
fn end_of_block(e: &Engine, block: u32) -> u32 {
    let first = u32::from(e.mem.u8(block + CACHE));
    let second = u32::from(e.mem.u8(block + CACHE + 1));
    let third = u32::from(e.mem.u8(block + CACHE + 2));
    (((second + third * 4 + first) * 2 + 0x1f) & 0xffff_fff0).wrapping_add(block)
}
// Typed from 00d41860
pub fn hkp_pred_gsk_agent3_cleanup(e: &mut Engine, entry: Ptr, data: Ptr, a: u32, b: u32) -> u32 {
    let (entry, data) = (entry.addr(), data.addr());
    e.call(CACHE_CLEANUP, &args![data + CACHE, a, b]);
    let next = end_of_block(e, data);
    e.mem.set_u8(entry + 2, 0);
    next
}
