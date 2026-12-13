use engine_core::prelude::*;
const CACHE: u32 = 0xc;
const GSK_INIT_OTHER: u32 = 0x00da_fcd0;
const GSK_INIT_TYPE_3: u32 = 0x00da_fe70;
fn end_of_block(e: &Engine, block: u32) -> u32 {
    let first = u32::from(e.mem.u8(block + CACHE));
    let second = u32::from(e.mem.u8(block + CACHE + 1));
    let third = u32::from(e.mem.u8(block + CACHE + 2));
    (((second + third * 4 + first) * 2 + 0x1f) & 0xffff_fff0).wrapping_add(block)
}
// Typed from 00d418d0
pub fn hkp_pred_gsk_agent3_create(e: &mut Engine, pair: Ptr, entry: Ptr, data: Ptr) -> u32 {
    let (pair, entry, data) = (pair.addr(), entry.addr(), data.addr());
    let shape_a = e.mem.u32(e.mem.u32(pair));
    let shape_b = e.mem.u32(e.mem.u32(pair + 4));
    let builder = if e.mem.u32(shape_b + 0xc) == 3 {
        GSK_INIT_TYPE_3
    } else {
        GSK_INIT_OTHER
    };
    e.call(builder, &args![data, shape_a, shape_b, pair + 0x20]);
    e.mem.set_u8(entry + 2, 0);
    let flags = e.mem.u8(data + 0xb);
    e.mem.set_u8(data + 0xb, flags & 0xef);
    e.mem.set_u32(data + CACHE, 0);
    end_of_block(e, data)
}
